use crate::text_width::{display_width, pad_to_width};
use crate::ui::resolved_theme::{ResolvedTheme, UiPalette};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

pub fn parse_markdown_to_lines(text: &str, theme: &ResolvedTheme) -> Vec<Line<'static>> {
    render(text, theme).0
}

/// The line (as drawn `width` columns wide) where the mark
/// `<!-- help:name -->` of `text` is, if it has one.
pub fn anchor_line(text: &str, theme: &ResolvedTheme, width: usize, name: &str) -> Option<usize> {
    let (lines, anchors) = render(text, theme);
    let at = anchors.into_iter().find(|(n, _)| n == name)?.1;
    let before: Vec<Line<'static>> = lines.into_iter().take(at).collect();
    Some(crate::ui::wrap::wrap_lines(before, width).len())
}

/// The styled lines of `text`, and where each `<!-- help:name -->` mark is
/// (its name and the index of the line after it).
fn render(text: &str, theme: &ResolvedTheme) -> (Vec<Line<'static>>, Vec<(String, usize)>) {
    let mut renderer = MarkdownLines {
        ui: theme.ui,
        lines: Vec::new(),
        current_spans: Vec::new(),
        bold: false,
        italic: false,
        link: false,
        table: None,
        anchors: Vec::new(),
    };
    for event in Parser::new_ext(text, Options::ENABLE_TABLES) {
        renderer.event(event);
    }
    renderer.flush();
    (renderer.lines, renderer.anchors)
}

/// The name of a `<!-- help:name -->` mark.
fn anchor_name(html: &str) -> Option<&str> {
    html.trim()
        .strip_prefix("<!-- help:")?
        .strip_suffix("-->")
        .map(str::trim)
}

/// Builds styled lines from Markdown events.
struct MarkdownLines {
    ui: UiPalette,
    lines: Vec<Line<'static>>,
    current_spans: Vec<Span<'static>>,
    bold: bool,
    italic: bool,
    link: bool,
    /// The table being read: its rows of cells, each cell its spans.
    table: Option<Table>,
    /// The `<!-- help:name -->` marks read so far and their line.
    anchors: Vec<(String, usize)>,
}

/// A Markdown table, drawn with aligned columns once it is read whole.
#[derive(Default)]
struct Table {
    rows: Vec<Vec<Vec<Span<'static>>>>,
    /// Rows of the header (drawn bold, with a rule under them).
    header_rows: usize,
}

/// Spaces between table columns.
const TABLE_GAP: &str = "  ";

impl MarkdownLines {
    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(t) => {
                let style = self.text_style();
                self.push_span(Span::styled(t.into_string(), style));
            }
            // Code reads by its color, without the backticks.
            Event::Code(c) => {
                let style = Style::default().fg(self.ui.special);
                self.push_span(Span::styled(c.into_string(), style));
            }
            Event::SoftBreak | Event::HardBreak => self.flush(),
            Event::Html(html) => {
                if let Some(name) = anchor_name(&html) {
                    self.flush();
                    self.anchors.push((name.to_string(), self.lines.len()));
                }
            }
            _ => {}
        }
    }

    /// Adds `span` to the table cell being read, else to the current line.
    fn push_span(&mut self, span: Span<'static>) {
        match self
            .table
            .as_mut()
            .and_then(|t| t.rows.last_mut())
            .and_then(|r| r.last_mut())
        {
            Some(cell) => cell.push(span),
            None => self.current_spans.push(span),
        }
    }

    /// One blank line between blocks, never two.
    fn blank(&mut self) {
        if self.lines.last().is_some_and(|l| l.width() > 0) {
            self.lines.push(Line::from(""));
        }
    }

    /// Draws the table read whole: columns as wide as their widest cell.
    fn flush_table(&mut self, table: Table) {
        let columns = table.rows.iter().map(Vec::len).max().unwrap_or(0);
        let text = |cell: &[Span]| cell.iter().map(|s| s.content.as_ref()).collect::<String>();
        let widths: Vec<usize> = (0..columns)
            .map(|c| {
                table
                    .rows
                    .iter()
                    .filter_map(|r| r.get(c))
                    .map(|cell| display_width(&text(cell)))
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        for (i, row) in table.rows.into_iter().enumerate() {
            let header = i < table.header_rows;
            let mut spans = Vec::new();
            for (c, cell) in row.into_iter().enumerate() {
                if c > 0 {
                    spans.push(Span::raw(TABLE_GAP));
                }
                let pad = widths[c].saturating_sub(display_width(&text(&cell)));
                spans.extend(cell.into_iter().map(|mut span| {
                    if header {
                        span.style = span.style.fg(self.ui.accent).add_modifier(Modifier::BOLD);
                    }
                    span
                }));
                spans.push(Span::raw(pad_to_width("", pad)));
            }
            self.lines.push(Line::from(spans));
            if header && i + 1 == table.header_rows {
                let rule =
                    widths.iter().sum::<usize>() + TABLE_GAP.len() * columns.saturating_sub(1);
                self.lines.push(Line::styled(
                    "─".repeat(rule),
                    Style::default().fg(self.ui.muted),
                ));
            }
        }
        self.blank();
    }

    /// Ends the current line, if it has text.
    fn flush(&mut self) {
        if !self.current_spans.is_empty() {
            self.lines
                .push(Line::from(std::mem::take(&mut self.current_spans)));
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush();
                self.blank();
                let prefix = match level {
                    HeadingLevel::H1 => "# ",
                    HeadingLevel::H2 => "## ",
                    HeadingLevel::H3 => "### ",
                    _ => "#### ",
                };
                self.current_spans.push(Span::styled(
                    prefix,
                    Style::default()
                        .fg(self.ui.warning)
                        .add_modifier(Modifier::BOLD),
                ));
            }
            Tag::Paragraph => self.flush(),
            Tag::Emphasis => self.italic = true,
            Tag::Strong => self.bold = true,
            Tag::Link { .. } => self.link = true,
            Tag::Item => {
                self.flush();
                self.current_spans
                    .push(Span::styled("• ", Style::default().fg(self.ui.accent)));
            }
            Tag::Table(_) => {
                self.flush();
                self.table = Some(Table::default());
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(table) = self.table.as_mut() {
                    table.rows.push(Vec::new());
                }
            }
            Tag::TableCell => {
                if let Some(row) = self.table.as_mut().and_then(|t| t.rows.last_mut()) {
                    row.push(Vec::new());
                }
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(_) => {
                for span in &mut self.current_spans {
                    span.style = span.style.fg(self.ui.warning).add_modifier(Modifier::BOLD);
                }
                self.flush();
                self.blank();
            }
            TagEnd::Paragraph => {
                self.flush();
                self.blank();
            }
            TagEnd::TableHead => {
                if let Some(table) = self.table.as_mut() {
                    table.header_rows = table.rows.len();
                }
            }
            TagEnd::Table => {
                if let Some(table) = self.table.take() {
                    self.flush_table(table);
                }
            }
            TagEnd::Emphasis => self.italic = false,
            TagEnd::Strong => self.bold = false,
            TagEnd::Link => self.link = false,
            TagEnd::Item => self.flush(),
            _ => {}
        }
    }

    /// Bold/italic as open; links underlined in the link color, other text strong.
    fn text_style(&self) -> Style {
        let mut style = Style::default();
        if self.bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        if self.italic {
            style = style.add_modifier(Modifier::ITALIC);
        }
        if self.link {
            style.fg(self.ui.link).add_modifier(Modifier::UNDERLINED)
        } else {
            style.fg(self.ui.strong)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_markdown_to_lines;
    use crate::ui::resolved_theme::ResolvedTheme;

    fn text(md: &str) -> Vec<String> {
        let theme = ResolvedTheme::from(&crate::config::theme::Theme::default());
        parse_markdown_to_lines(md, &theme)
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn tables_are_aligned_and_code_has_no_backticks() {
        let lines =
            text("| Key | Action |\n| :--- | :--- |\n| `F1` | Help |\n| `Ctrl+O` | Panels |\n");
        assert_eq!(lines[0], "Key     Action");
        assert!(lines[1].starts_with('─'));
        assert_eq!(lines[2], "F1      Help");
        assert_eq!(lines[3], "Ctrl+O  Panels");
    }

    #[test]
    fn blocks_are_parted_by_a_single_blank_line() {
        let lines = text("# Title\n\nText.\n\n## Next\n\nMore.");
        assert!(
            !lines.windows(2).any(|w| w[0].is_empty() && w[1].is_empty()),
            "{lines:?}"
        );
    }
}

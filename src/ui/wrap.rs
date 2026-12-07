//! Word wrapping by display width (help, release notes, About box, plugin
//! manager details). The only wrapping helper in the UI: [`wrap_lines`] keeps
//! span styles, [`wrap_text`] is the plain-text form and [`wrap_key_hints`]
//! wraps the key help at the bottom of a dialog.

use crate::ui::text_width::{display_width, split_at_column};
use ratatui::style::Style;
use ratatui::text::{Line, Span};

/// Wraps `lines` at `width` display columns, breaking at whitespace and
/// splitting words longer than a line. Whitespace at a break is dropped.
/// A `width` of 0 is treated as 1 so the loop always makes progress.
pub fn wrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let mut wrapped = Vec::new();
    for line in lines {
        let total: usize = line.spans.iter().map(|s| display_width(&s.content)).sum();
        if total <= width {
            wrapped.push(line);
            continue;
        }
        let mut out = LineBuilder::new(width);
        for span in line.spans {
            for (token, is_space) in tokens(&span.content) {
                out.push(token, is_space, span.style);
            }
        }
        wrapped.extend(out.finish());
    }
    wrapped
}

/// Plain-text form of [`wrap_lines`]: each `\n`-separated line of `text` is
/// wrapped at `width` display columns.
pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let lines = text.lines().map(|l| Line::raw(l.to_string())).collect();
    wrap_lines(lines, width)
        .into_iter()
        .map(|line| line.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect()
}

/// Wraps a key help line such as `[p] Pause  [s] Skip  [Esc] Close` at
/// `width` display columns, breaking only between its entries (separated
/// by two spaces) so a key never parts from its label. An entry wider than
/// a line is wrapped by words.
pub fn wrap_key_hints(text: &str, width: usize) -> Vec<String> {
    const GAP: &str = "  ";
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    for entry in text.split(GAP).map(str::trim).filter(|e| !e.is_empty()) {
        let gap = if current.is_empty() { 0 } else { GAP.len() };
        if !current.is_empty() && display_width(&current) + gap + display_width(entry) > width {
            lines.push(std::mem::take(&mut current));
        }
        if display_width(entry) > width {
            let mut parts = wrap_text(entry, width);
            current = parts.pop().unwrap_or_default().trim_end().to_string();
            lines.extend(parts.into_iter().map(|p| p.trim_end().to_string()));
            continue;
        }
        if !current.is_empty() {
            current.push_str(GAP);
        }
        current.push_str(entry);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Splits `text` into alternating word / whitespace tokens.
fn tokens(text: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_space = None;
    for (i, c) in text.char_indices() {
        let space = c.is_whitespace();
        if in_space.is_some_and(|s| s != space) {
            out.push((&text[start..i], !space));
            start = i;
        }
        in_space = Some(space);
    }
    if start < text.len() {
        out.push((&text[start..], in_space.unwrap_or(false)));
    }
    out
}

/// Accumulates styled tokens into lines of at most `width` columns.
struct LineBuilder {
    width: usize,
    done: Vec<Line<'static>>,
    spans: Vec<Span<'static>>,
    used: usize,
}

impl LineBuilder {
    fn new(width: usize) -> Self {
        Self {
            width,
            done: Vec::new(),
            spans: Vec::new(),
            used: 0,
        }
    }

    fn break_line(&mut self) {
        self.done.push(Line::from(std::mem::take(&mut self.spans)));
        self.used = 0;
    }

    fn push(&mut self, token: &str, is_space: bool, style: Style) {
        let w = display_width(token);
        if is_space {
            if self.used > 0 && self.used + w <= self.width {
                self.spans.push(Span::styled(token.to_string(), style));
                self.used += w;
            }
            return;
        }
        if self.used + w > self.width && self.used > 0 {
            self.break_line();
        }
        let mut rest = token;
        while display_width(rest) > self.width - self.used {
            let (head, tail) = split_at_column(rest, self.width - self.used);
            let (head, tail) = if head.is_empty() {
                // A grapheme wider than the line: emit it alone.
                let first = tail.chars().next().map_or(0, char::len_utf8);
                tail.split_at(first)
            } else {
                (head, tail)
            };
            self.spans.push(Span::styled(head.to_string(), style));
            self.break_line();
            rest = tail;
        }
        if !rest.is_empty() {
            self.spans.push(Span::styled(rest.to_string(), style));
            self.used += display_width(rest);
        }
    }

    fn finish(mut self) -> Vec<Line<'static>> {
        if !self.spans.is_empty() {
            self.done.push(Line::from(self.spans));
        }
        self.done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_at_whitespace_and_drops_break_space() {
        assert_eq!(wrap_text("aaa bbb ccc", 7), vec!["aaa bbb", "ccc"]);
    }

    #[test]
    fn key_hints_break_between_entries() {
        let hint = " [p] Pause/Resume  [s] Skip file  [Esc] Minimize ";
        assert_eq!(
            wrap_key_hints(hint, 31),
            vec!["[p] Pause/Resume  [s] Skip file", "[Esc] Minimize"]
        );
        assert_eq!(
            wrap_key_hints(hint, 30),
            vec!["[p] Pause/Resume", "[s] Skip file  [Esc] Minimize"]
        );
    }

    #[test]
    fn key_hints_that_fit_stay_on_one_line() {
        assert_eq!(
            wrap_key_hints("[a] One  [b] Two", 80),
            vec!["[a] One  [b] Two"]
        );
    }

    #[test]
    fn a_key_hint_wider_than_the_line_is_wrapped_by_words() {
        assert_eq!(
            wrap_key_hints("[a] One  [Space] Stage or unstage  [b] Two", 12),
            vec!["[a] One", "[Space]", "Stage or", "unstage", "[b] Two"]
        );
    }

    #[test]
    fn splits_long_words() {
        assert_eq!(wrap_text("abcdefgh", 3), vec!["abc", "def", "gh"]);
    }

    #[test]
    fn zero_width_terminates() {
        let lines = wrap_text("abc def", 0);
        assert_eq!(lines, vec!["a", "b", "c", "d", "e", "f"]);
    }

    #[test]
    fn utf8_and_wide_chars_fit_in_columns() {
        let text = "Realiza auditorías de verificación de cumplimiento 日本語の文章";
        for line in wrap_text(text, 15) {
            assert!(display_width(&line) <= 15, "{line}");
        }
        assert_eq!(wrap_text("日本語", 1), vec!["日", "本", "語"]);
    }

    #[test]
    fn keeps_empty_lines_and_styles() {
        assert_eq!(wrap_text("a\n\nb", 5), vec!["a", "", "b"]);
        let style = Style::default().fg(ratatui::style::Color::Red);
        let lines = wrap_lines(vec![Line::from(Span::styled("xx yy", style))], 2);
        assert_eq!(lines.len(), 2);
        assert!(
            lines
                .iter()
                .all(|l| l.spans.iter().all(|s| s.style == style))
        );
    }
}

use super::centered_rect_in;
use crate::app::state::popup::{FileAttributesDialog, InfoPanel};
use crate::config::localization::t;
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

impl DialogView for InfoPanel {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let area = centered_rect_in(55, 55, cx.area);
        f.render_widget(Clear, area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(cx.theme.ui.accent))
            .title(self.title.as_str())
            .style(Style::default().bg(cx.theme.popup_bg));

        let text_lines: Vec<Line> = self
            .lines
            .iter()
            .map(|l| Line::from(Span::raw(format!(" {}", l))))
            .collect();

        let paragraph = Paragraph::new(text_lines)
            .block(block)
            .style(Style::default().fg(cx.theme.popup_fg));

        f.render_widget(paragraph, area);
    }
}

impl DialogView for FileAttributesDialog {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size) = (cx.theme, cx.area);
        let FileAttributesDialog {
            attrs,
            mode_input,
            notice,
            ..
        } = self;
        {
            let area = centered_rect_in(65, 45, size);
            f.render_widget(Clear, area);

            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.popup_border))
                .title(t("prompt_attributes_title"))
                .style(Style::default().bg(theme.popup_bg));

            let path_str = attrs.path.to_string_lossy();
            let file_name = attrs
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path_str.to_string());
            let readonly_status = if attrs.readonly {
                t("info_yes")
            } else {
                t("info_no")
            };

            let format_time = |t_val: Option<std::time::SystemTime>| {
                t_val
                    .map(|st| {
                        let datetime: chrono::DateTime<chrono::Local> = st.into();
                        datetime.format("%Y-%m-%d %H:%M:%S").to_string()
                    })
                    .unwrap_or_else(|| t("info_na"))
            };

            let modified_str = format_time(attrs.modified);
            let created_str = format_time(attrs.created);

            let text = t("info_attrs_text")
                .replacen("{}", &file_name, 1)
                .replacen("{}", &path_str, 1)
                .replacen("{}", &attrs.size.to_string(), 1)
                .replacen("{}", &attrs.owner, 1)
                .replacen("{}", &attrs.nlinks.to_string(), 1)
                .replacen("{}", &readonly_status, 1)
                .replacen("{}", &modified_str, 1)
                .replacen("{}", &created_str, 1)
                .replacen("{}", mode_input, 1);
            let mut lines: Vec<Line> = text.lines().map(Line::from).collect();
            if let Some(notice) = notice {
                show_notice(&mut lines, notice, theme.ui.error);
            }

            let paragraph = Paragraph::new(lines)
                .block(block)
                .style(Style::default().fg(theme.popup_fg));

            f.render_widget(paragraph, area);
            register_readonly_row(area);
        }
    }
}

/// The mode line: the line of the ninth (last) value of `info_attrs_text`.
fn mode_line() -> Option<usize> {
    const MODE_VALUE: usize = 9;
    let mut seen = 0;
    t("info_attrs_text").lines().position(|line| {
        seen += line.matches("{}").count();
        seen >= MODE_VALUE
    })
}

/// Puts `notice` under the mode line, in the error color, over the blank
/// line that follows it (inserted if there is none).
fn show_notice(lines: &mut Vec<Line<'_>>, notice: &str, color: ratatui::style::Color) {
    let at = mode_line().map_or(lines.len(), |line| (line + 1).min(lines.len()));
    let line = Line::styled(format!(" {notice}"), Style::default().fg(color));
    match lines.get_mut(at) {
        Some(blank) if blank.width() == 0 => *blank = line,
        _ => lines.insert(at, line),
    }
}

/// The read-only line (the sixth value of `info_attrs_text`) toggles the
/// flag on click, as `r` does.
fn register_readonly_row(area: Rect) {
    const READONLY_VALUE: usize = 6;
    let mut seen = 0;
    let line = t("info_attrs_text").lines().position(|line| {
        seen += line.matches("{}").count();
        seen >= READONLY_VALUE
    });
    if let Some(line) = line {
        let inner = area.inner(ratatui::layout::Margin::new(1, 1));
        let y = inner.y + line as u16;
        if y < inner.bottom() {
            crate::ui::popup::kit::mouse::keys(
                Rect::new(inner.x, y, inner.width, 1),
                crate::ui::popup::kit::mouse::key(crossterm::event::KeyCode::Char('r')),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Color;

    /// QC-04: the notice goes right under the mode, where it is seen.
    #[test]
    fn the_notice_goes_under_the_mode() {
        let text = t("info_attrs_text").replace("{}", "644");
        let mut lines: Vec<Line> = text.lines().map(Line::from).collect();
        let count = lines.len();
        show_notice(&mut lines, "refused", Color::Red);
        let mode = mode_line().expect("the text has a mode line");
        assert!(lines[mode].to_string().contains("644"));
        assert_eq!(lines[mode + 1].to_string(), " refused");
        assert!(lines.len() <= count + 1);
    }
}

use super::centered_rect_in;
use crate::app::state::popup::InfoPanel;
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::{
    Frame,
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

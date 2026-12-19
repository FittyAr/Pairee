//! File information (Ctrl+L) drawn in place of the passive panel.

use crate::config::localization::t;
use crate::ui::resolved_theme::ResolvedTheme;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

/// Draws `lines` in a panel-colored box over `area`.
pub fn draw(f: &mut Frame, area: Rect, lines: &[String], theme: &ResolvedTheme) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.popup_border))
        .title(Line::from(Span::styled(
            t("info_panel_title"),
            Style::default()
                .fg(theme.header_fg)
                .add_modifier(Modifier::BOLD),
        )))
        .style(Style::default().bg(theme.panel_bg));
    let text: Vec<Line> = lines.iter().map(|l| Line::from(format!(" {l}"))).collect();
    f.render_widget(
        Paragraph::new(text)
            .block(block)
            .style(Style::default().fg(theme.panel_fg)),
        area,
    );
}

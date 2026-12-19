//! Draws the success messages of [`crate::app::state::toasts`] in the
//! bottom-right corner, above the key bar.

use crate::app::state::AppState;
use crate::ui::resolved_theme::ResolvedTheme;
use crate::ui::text_width::display_width;
use crate::ui::wrap::wrap_text;
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::Line,
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

/// Widest message box, borders included.
const MAX_WIDTH: u16 = 48;

/// Columns between a box and the right edge of the screen.
const MARGIN: u16 = 1;

/// Paints the messages bottom up, the newest lowest, above `fkeys` (the
/// key bar; the bottom of the screen when it is hidden).
pub fn render(f: &mut Frame, state: &AppState, theme: &ResolvedTheme, fkeys: Rect) {
    let screen = f.area();
    let mut bottom = if fkeys.height > 0 {
        fkeys.y
    } else {
        screen.bottom()
    };
    let width = MAX_WIDTH.min(screen.width.saturating_sub(MARGIN));
    if width < 4 {
        return;
    }
    let text_width = usize::from(width - 2);
    for toast in state.toasts.items().iter().rev() {
        let lines: Vec<String> = toast
            .text
            .lines()
            .flat_map(|line| wrap_text(line, text_width))
            .collect();
        let used = lines.iter().map(|l| display_width(l)).max().unwrap_or(0);
        let box_width = u16::try_from(used + 2).unwrap_or(width).min(width);
        let height = u16::try_from(lines.len() + 2).unwrap_or(u16::MAX);
        if bottom < screen.y + height {
            break;
        }
        bottom -= height;
        let area = Rect {
            x: screen.right().saturating_sub(box_width + MARGIN),
            y: bottom,
            width: box_width,
            height,
        };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.ui.success))
            .style(Style::default().bg(theme.popup_bg).fg(theme.popup_fg));
        f.render_widget(Clear, area);
        f.render_widget(
            Paragraph::new(lines.into_iter().map(Line::raw).collect::<Vec<_>>()).block(block),
            area,
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::test_harness::Harness;

    #[test]
    fn a_success_shows_without_a_dialog_and_goes_away() {
        let mut h = Harness::new();
        h.state.toast("Configuration saved.");
        h.render();
        h.assert_screen("Configuration saved.");
        assert!(
            h.state.dialogs.is_empty(),
            "the keys still go to the panels"
        );
        let later = std::time::Instant::now() + crate::app::state::toasts::TOAST_DURATION;
        assert!(h.state.toasts.expire(later));
        h.render();
        h.assert_no_screen("Configuration saved.");
    }
}

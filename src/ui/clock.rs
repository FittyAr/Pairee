//! The clock (Settings › Interface › *Clock*): at the right end of the menu
//! bar, or over the top-right corner of the panels while the bar is hidden
//! (as in Far). Hours and minutes: the event loop repaints when the minute
//! changes ([`crate::app::app::events`]).

use crate::config::settings::Settings;
use crate::ui::resolved_theme::ResolvedTheme;
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Paragraph, Widget},
};

/// Columns the clock takes, its padding included.
pub const WIDTH: u16 = 7;

/// The time as the clock shows it (` 14:05 `).
pub fn text() -> String {
    chrono::Local::now().format(" %H:%M ").to_string()
}

/// The clock sits over the top-right corner of the panels: it is on and
/// the menu bar is not always shown.
pub fn in_corner(settings: &Settings) -> bool {
    settings.interface_clock && !settings.interface_always_show_menu_bar
}

/// Paints the clock at the right end of the top row of `screen`.
pub fn render_in_corner(f: &mut Frame, screen: Rect, theme: &ResolvedTheme) {
    if screen.width < WIDTH * 3 || screen.height == 0 {
        return;
    }
    let area = Rect::new(screen.right() - WIDTH, screen.y, WIDTH, 1);
    Paragraph::new(text())
        .style(Style::default().bg(theme.ui.muted).fg(theme.panel_fg))
        .render(area, f.buffer_mut());
}

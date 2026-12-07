//! Drive selection, context menu, and archive commands rendering.

use super::super::centered_rect_in;
use crate::app::state::ActivePanel;
use crate::config::localization::t;
use crate::ui::popup::kit::{ListPopup, Scroll, marked};
use crate::ui::resolved_theme::ResolvedTheme;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
};
use std::path::Path;

/// The rect of `panel`.
fn panel_rect(panel: ActivePanel, left: Rect, right: Rect) -> Rect {
    match panel {
        ActivePanel::Left => left,
        ActivePanel::Right => right,
    }
}

/// `items` with a `>` marker on the cursor row.
fn marked_rows(items: &[String], cursor: usize, style: Style) -> Vec<(String, Style)> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| (marked(item, i == cursor), style))
        .collect()
}

/// A plain menu popup (no hint, no empty text).
fn menu_popup(
    area: Rect,
    title: String,
    border: Color,
    rows: Vec<(String, Style)>,
    cursor: usize,
) -> ListPopup<'static> {
    ListPopup {
        area,
        title,
        border,
        empty: None,
        header: Vec::new(),
        rows,
        cursor,
        scroll: Scroll::HalfPage,
        hint: None,
        scrollbar: None,
    }
}

pub fn render_drive_select(
    f: &mut Frame,
    theme: &ResolvedTheme,
    (left_rect, right_rect): (Rect, Rect),
    panel: &ActivePanel,
    drives: &[String],
    cursor_idx: usize,
) {
    let panel_label = match panel {
        ActivePanel::Left => t("menu_left"),
        ActivePanel::Right => t("menu_right"),
    };
    let panel_label = crate::ui::hotkey::strip_hotkey(&panel_label);
    menu_popup(
        centered_rect_in(35, 60, panel_rect(*panel, left_rect, right_rect)),
        t("popup_select_drive").replacen("{}", &panel_label, 1),
        theme.popup_border,
        marked_rows(drives, cursor_idx, theme.popup_fg()),
        cursor_idx,
    )
    .render(f, theme);
}

pub fn render_context_menu(
    f: &mut Frame,
    theme: &ResolvedTheme,
    (left_rect, right_rect): (Rect, Rect),
    active_panel: ActivePanel,
    items: &[String],
    cursor_idx: usize,
) {
    let title = t("popup_actions");
    menu_popup(
        fitted_menu_area(
            &title,
            items,
            panel_rect(active_panel, left_rect, right_rect),
        ),
        title,
        theme.popup_border,
        marked_rows(items, cursor_idx, theme.popup_fg()),
        cursor_idx,
    )
    .render(f, theme);
}

/// A menu box as big as its rows (and title) need, centered on `within`
/// and never larger than it (longer lists scroll).
fn fitted_menu_area(title: &str, items: &[String], within: Rect) -> Rect {
    use crate::ui::text_width::display_width;
    let widest = items
        .iter()
        .map(|item| display_width(&marked(item, false)))
        .chain(std::iter::once(display_width(title)))
        .max()
        .unwrap_or(0);
    // The borders around the rows.
    let width = u16::try_from(widest + 2).unwrap_or(u16::MAX);
    let height = u16::try_from(items.len() + 2).unwrap_or(u16::MAX);
    super::super::centered_area(width, height, within)
}

pub fn render_archive_commands_menu(
    f: &mut Frame,
    theme: &ResolvedTheme,
    size: Rect,
    archive_path: &Path,
    items: &[String],
    cursor_idx: usize,
) {
    let title =
        t("popup_archive_commands").replacen("{}", &crate::fs::file_name_lossy(archive_path), 1);
    ListPopup {
        empty: Some(t("no_archive_commands")),
        hint: Some(t("archive_commands_hint")),
        ..menu_popup(
            centered_rect_in(60, 45, size),
            title,
            theme.ui.warning,
            marked_rows(items, cursor_idx, theme.popup_fg()),
            cursor_idx,
        )
    }
    .render(f, theme);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The context menu is as big as its entries, not half the panel wide
    /// and most of it high.
    #[test]
    fn the_context_menu_fits_its_entries() {
        let items: Vec<String> = [
            "View",
            "Edit",
            "Copy",
            "Move",
            "Rename",
            "Delete",
            "A longer one",
        ]
        .map(String::from)
        .to_vec();
        let panel = Rect::new(0, 1, 60, 40);
        let area = fitted_menu_area(" Actions ", &items, panel);
        let widest = marked("A longer one", false).len() as u16;
        assert_eq!((area.width, area.height), (widest + 2, 9));
        assert_eq!(area.x, (60 - area.width) / 2, "centered on the panel");
        // A list longer than the panel is capped by it (and scrolls).
        let many: Vec<String> = (0..80).map(|i| i.to_string()).collect();
        assert_eq!(fitted_menu_area("t", &many, panel).height, 40);
    }
}

//! Drive selection, context menu, and archive commands rendering.

use super::super::centered_rect_in;
use crate::app::state::ActivePanel;
use crate::config::localization::t;
use crate::fs::volume::VolumeInfo;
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
    (screen, (left_rect, right_rect)): (Rect, (Rect, Rect)),
    panel: &ActivePanel,
    (drives, volumes): (&[String], &[Option<VolumeInfo>]),
    cursor_idx: usize,
) {
    use crate::ui::text_width::{display_width, pad_to_width, shorten_left};
    let panel_label = match panel {
        ActivePanel::Left => t("menu_left"),
        ActivePanel::Right => t("menu_right"),
    };
    let panel_label = crate::ui::hotkey::strip_hotkey(&panel_label);
    let title = t("popup_select_drive").replacen("{}", &panel_label, 1);
    let volume = |i: usize| volumes.get(i).and_then(Option::as_ref);
    let names: Vec<String> = drives
        .iter()
        .enumerate()
        .map(
            |(i, drive)| match volume(i).and_then(|v| v.label.as_deref()) {
                Some(label) => format!("{drive} ({label})"),
                None => drive.clone(),
            },
        )
        .collect();
    let details = drive_details(&(0..drives.len()).map(volume).collect::<Vec<_>>());
    let names_width = names.iter().map(|n| display_width(n)).max().unwrap_or(0);
    let details_width = details.iter().map(|d| display_width(d)).max().unwrap_or(0);
    let full: Vec<String> = names
        .iter()
        .map(|n| {
            format!(
                "{}  {}",
                pad_to_width(n, names_width),
                " ".repeat(details_width)
            )
        })
        .collect();
    let area = drive_list_area(
        &title,
        &full,
        panel_rect(*panel, left_rect, right_rect),
        screen,
    );
    // What still does not fit is cut at the start, with `…`: the end of a
    // mount path is what tells it apart. The details stay whole.
    let room = usize::from(area.width.saturating_sub(2)).saturating_sub(MARK_WIDTH);
    let name_room = room.saturating_sub(details_width + 2).min(names_width);
    let drives: Vec<String> = names
        .iter()
        .zip(&details)
        .map(|(name, detail)| {
            if detail.is_empty() || name_room == 0 {
                shorten_left(name, room)
            } else {
                format!(
                    "{}  {detail}",
                    pad_to_width(&shorten_left(name, name_room), name_room)
                )
            }
        })
        .collect();
    menu_popup(
        area,
        title,
        theme.popup_border,
        marked_rows(&drives, cursor_idx, theme.popup_fg()),
        cursor_idx,
    )
    .render(f, theme);
}

/// The file system, free space and size of each drive, in aligned
/// columns; empty for a drive that did not answer.
fn drive_details(volumes: &[Option<&VolumeInfo>]) -> Vec<String> {
    use crate::ui::panel::helpers::format_file_size;
    use crate::ui::text_width::pad_to_width;
    let fs_width = volumes
        .iter()
        .flatten()
        .filter_map(|v| v.fs_type.as_deref())
        .map(crate::ui::text_width::display_width)
        .max()
        .unwrap_or(0);
    volumes
        .iter()
        .map(|volume| {
            volume.map_or_else(String::new, |v| {
                let space = t("drive_free_of")
                    .replacen("{}", &format!("{:>8}", format_file_size(v.free)), 1)
                    .replacen("{}", &format!("{:>8}", format_file_size(v.total)), 1);
                let fs = v.fs_type.as_deref().unwrap_or("");
                format!("{}  {space}", pad_to_width(fs, fs_width))
            })
        })
        .collect()
}

/// Columns [`marked`] adds around an entry.
const MARK_WIDTH: usize = 5;

/// The drive list's box: centered on `panel`, 60 % of its height and at
/// least 35 % of its width, wider when an entry or the title needs it, up
/// to the whole `screen` width.
fn drive_list_area(title: &str, drives: &[String], panel: Rect, screen: Rect) -> Rect {
    crate::ui::popup::place_popup(drive_list_rect(title, drives, panel, screen), screen)
}

/// [`drive_list_area`] before the user moves it.
fn drive_list_rect(title: &str, drives: &[String], panel: Rect, screen: Rect) -> Rect {
    use crate::ui::text_width::display_width;
    let widest = drives
        .iter()
        .map(|d| display_width(d) + MARK_WIDTH)
        .chain(std::iter::once(display_width(title)))
        .max()
        .unwrap_or(0);
    let width = u16::try_from(widest + 2)
        .unwrap_or(u16::MAX)
        .max(panel.width * 35 / 100)
        .min(screen.width);
    let area = super::super::centered_area(width, panel.height * 60 / 100, panel);
    // Centered on the panel, then moved left or right to stay on screen.
    let centered = i32::from(panel.x) + (i32::from(panel.width) - i32::from(width)) / 2;
    let last = i32::from(screen.right().saturating_sub(width));
    let x = u16::try_from(centered.min(last).max(i32::from(screen.x))).unwrap_or(screen.x);
    Rect { x, width, ..area }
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

    /// A long mount path widens the drive list past its panel, up to the
    /// screen, instead of being cut at the box's edge.
    #[test]
    fn the_drive_list_widens_for_a_long_mount_path() {
        let screen = Rect::new(0, 0, 120, 40);
        let left = Rect::new(0, 1, 60, 36);
        let short = vec!["/".to_string(), "/home".to_string()];
        let base = drive_list_rect(" T ", &short, left, screen);
        assert_eq!(
            (base.width, base.height),
            (21, 21),
            "35 % × 60 % of the panel"
        );
        assert_eq!(base.x, (60 - 21) / 2, "centered on the panel");
        let title = " Select Drive (Left) ";
        let titled = drive_list_rect(title, &short, left, screen);
        assert_eq!(usize::from(titled.width), title.len() + 2, "the title fits");
        let long_path = format!("/run/media/user/{}", "x".repeat(60));
        let drives = vec!["/".to_string(), long_path.clone()];
        let area = drive_list_rect(" Select Drive (Left) ", &drives, left, screen);
        assert_eq!(usize::from(area.width), long_path.len() + MARK_WIDTH + 2);
        assert!(area.right() <= screen.right(), "{area:?}");
        // Wider than the screen: the box takes the screen.
        let huge = vec!["/".repeat(300)];
        let area = drive_list_rect(" Select Drive (Left) ", &huge, left, screen);
        assert_eq!((area.x, area.width), (0, 120));
    }
}

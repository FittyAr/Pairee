use crate::app::state::{PanelState, PanelViewMode};
use crate::config::localization::t;
use crate::config::settings::Settings;
use crate::fs::FileEntry;
use crate::ui::text_width::{display_width, shorten_left, truncate_to_width};
use std::time::SystemTime;

/// The whole panel title (path, badges, view mode and sort letter).
#[cfg(test)]
pub(crate) fn build_panel_title(panel: &PanelState, settings: &Settings) -> String {
    fit_panel_title(panel, settings, usize::MAX)
}

/// The panel title in at most `width` columns where possible: a long path
/// is cut from the left so the badges after it (server, git branch, panel
/// filter, view mode, loading) stay visible.
pub(crate) fn fit_panel_title(panel: &PanelState, settings: &Settings, width: usize) -> String {
    let mode_label = match panel.view_mode {
        PanelViewMode::Brief => t("panel_mode_brief"),
        PanelViewMode::Medium => t("panel_mode_medium"),
        PanelViewMode::Full => t("panel_mode_full"),
        PanelViewMode::Wide => t("panel_mode_wide"),
        PanelViewMode::Detailed => t("panel_mode_detailed"),
        PanelViewMode::Descriptions => t("panel_mode_desc"),
        PanelViewMode::FileOwners => t("panel_mode_owners"),
        PanelViewMode::FileLinks => t("panel_mode_links"),
        PanelViewMode::AltFull => t("panel_mode_alt"),
    };

    let sort_letter = if settings.show_sort_mode_letter {
        let letter = panel.sort_field.letter();
        let rev = if panel.sort_reverse { "▼" } else { "▲" };
        format!("|{}{}", letter, rev)
    } else {
        String::new()
    };

    let remote_suffix = if let Some(conn) = panel.source.remote() {
        let kind = crate::config::localization::t(conn.info().kind.label_key());
        format!(" [{kind}: {}]", conn.user_at_host())
    } else {
        String::new()
    };

    let git_branch = panel.git_branch.as_deref().filter(|_| settings.git_enabled);
    let git_badge = |name: &str| format!(" [git: {name}]");

    let branch = if panel.found.is_some() {
        format!(" {}", t("panel_found_view"))
    } else if panel.branch_view {
        format!(" {}", t("panel_branch_view"))
    } else {
        String::new()
    };

    // The panel filter persists across folders, so the title always says
    // when it hides files.
    let filter = match panel.filter_mask.as_deref().filter(|m| !m.is_empty()) {
        Some(mask) => format!(" {}", t("panel_filter_badge").replace("{}", mask)),
        None => String::new(),
    };

    // The quick filter dims what it does not match and lists its matches
    // first: the title says it is on.
    let quick = match panel.quick_filter_mask.as_deref().filter(|m| !m.is_empty()) {
        Some(text) => format!(" {}", t("panel_quick_filter_badge").replace("{}", text)),
        None => String::new(),
    };

    let found = panel.branch_progress().filter(|_| panel.is_loading());
    let loading = if let Some(status) = panel.restore_status() {
        use crate::app::state::restore_check::RestoreStatus;
        format!(
            " {}",
            t(match status {
                RestoreStatus::Connecting => "panel_connecting",
                RestoreStatus::Unavailable => "panel_unavailable",
            })
        )
    } else if let Some(found) = found {
        format!(
            " {}",
            t("panel_branch_loading").replace("{}", &found.to_string())
        )
    } else if panel.is_loading() {
        format!(" {}", t("panel_loading"))
    } else if panel.dir_sizes.is_running() {
        format!(" {}", t("dir_size_title_running"))
    } else {
        String::new()
    };

    let badges_with = |git: &str| {
        format!(
            "{}{}{}{}{} [{}{}]{} ",
            remote_suffix, git, branch, filter, quick, mode_label, sort_letter, loading,
        )
    };
    let mut badges = badges_with(&git_branch.map(git_badge).unwrap_or_default());
    // When even a path cut to "…" leaves no room, a long branch name gives
    // way too, so the view mode badge after it is not cut off.
    if let Some(name) = git_branch
        && display_width(&badges) + 2 > width
    {
        let excess = display_width(&badges) + 2 - width;
        let keep = display_width(name).saturating_sub(excess).max(1);
        badges = badges_with(&git_badge(&truncate_to_width(name, keep)));
    }
    let room = width.saturating_sub(display_width(&badges) + 1);
    format!(" {}{}", shorten_left(&panel.path_text(), room), badges)
}

/// The shown entries: from `peek` when a file drag scrolled the view (see
/// `app::mouse::file_drag`), else the panel's stable view
/// ([`visible_range`]).
pub(crate) fn shown_range(
    panel: &PanelState,
    height: usize,
    peek: Option<usize>,
) -> (usize, usize) {
    let Some(peek) = peek else {
        return visible_range(panel, height);
    };
    let len = panel.entries.len();
    let start = peek.min(len.saturating_sub(height));
    (start, start + height.min(len - start))
}

/// The `height` entries shown from the panel's first shown entry, scrolled
/// only as far as needed to keep the cursor in view (the new first entry
/// is stored back in the panel).
pub(crate) fn visible_range(panel: &PanelState, height: usize) -> (usize, usize) {
    let len = panel.entries.len();
    let start = follow_cursor(panel.scroll_top.get(), panel.cursor_index, height, len);
    panel.scroll_top.set(start);
    (start, start + height.min(len.saturating_sub(start)))
}

/// First shown entry: `top` unless the cursor is above it or below the
/// `height` rows from it, and never leaving rows empty at the end.
fn follow_cursor(top: usize, cursor: usize, height: usize, len: usize) -> usize {
    let height = height.max(1);
    crate::ui::scrollbar::follow_scroll(cursor, top, height).min(len.saturating_sub(height))
}

/// Entries in `start..end`, or nothing when the range is out of bounds
/// (never panics while drawing, even if entries changed underneath).
pub(crate) fn visible_slice(panel: &PanelState, start: usize, end: usize) -> &[FileEntry] {
    panel.entries.get(start..end).unwrap_or_default()
}

/// The mark before a name, as Midnight Commander shows it: `/` a folder,
/// `~` a link to a folder, `@` a link to a file, `!` a broken link; with
/// `special`, `|` a named pipe, `=` a socket and `#` a device (as
/// `ls -F`).
pub(crate) fn entry_kind_mark(entry: &FileEntry, special: bool) -> &'static str {
    match (entry.is_symlink, entry.broken_link, entry.is_dir) {
        _ if entry.name == ".." => "",
        (true, true, _) => "!",
        (true, false, true) => "~",
        (true, false, false) => "@",
        (false, _, true) => "/",
        (false, _, false) => entry
            .special
            .filter(|_| special)
            .map_or("", crate::fs::special::SpecialKind::mark),
    }
}

/// Git status, kind mark (see [`entry_kind_mark`]) and name.
pub(crate) fn entry_display_name(
    entry: &FileEntry,
    git_status: Option<&str>,
    special: bool,
) -> String {
    let prefix = match git_status {
        Some(st) => format!("[{}] ", st),
        None => String::new(),
    };
    format!("{prefix}{}{}", entry_kind_mark(entry, special), entry.name)
}

/// Display name truncated to `max_width` terminal columns (Unicode-aware).
pub(crate) fn entry_display_name_truncated(
    entry: &FileEntry,
    max_width: usize,
    git_status: Option<&str>,
    special: bool,
) -> String {
    truncate_to_width(&entry_display_name(entry, git_status, special), max_width)
}

/// A size in binary units (KiB, MiB, GiB...), the units Pairee shows
/// everywhere (the viewer, the transfers): one decimal below 100 and none
/// above, so a size column never needs more than 8 cells (`1023 KiB`).
pub(crate) fn format_file_size(size: u64) -> String {
    const UNITS: [&str; 6] = ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    if size < 1024 {
        return format!("{size} B");
    }
    let mut value = size as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    // 99.96 would round up to "100.0": compare the rounded value.
    if value < 99.95 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.0} {}", UNITS[unit])
    }
}

/// A computed folder size, with the "incomplete" marker when part of the
/// tree could not be read.
pub(crate) fn dir_size_text(size: &crate::fs::du::DirSize) -> String {
    let text = format_file_size(size.bytes);
    if size.partial {
        t("dir_size_partial").replace("{}", &text)
    } else {
        text
    }
}

/// Size text for `entry`: the file size, the computed folder size (marked
/// when partial or still being measured), or `None` for a folder that is
/// not measured or holds no bytes at all (its `<DIR>` label says more than
/// "0 B", which reads like the size of a file).
pub(crate) fn entry_size_text(panel: &PanelState, entry: &FileEntry) -> Option<String> {
    if !entry.is_dir {
        return Some(format_file_size(entry.size));
    }
    if let Some(size) = panel.dir_sizes.get(&entry.path) {
        return (size.bytes > 0 || size.partial).then(|| dir_size_text(size));
    }
    panel
        .dir_sizes
        .progress()
        .filter(|p| p.target == entry.path)
        .map(|p| t("dir_size_running").replace("{}", &format_file_size(p.bytes)))
}

pub(crate) fn format_date(time: Option<SystemTime>) -> String {
    match time {
        Some(t) => {
            let dt: chrono::DateTime<chrono::Local> = t.into();
            dt.format("%d/%m/%Y %H:%M").to_string()
        }
        None => String::new(),
    }
}

/// Free space computed by the last listing (never queried while drawing).
pub(crate) fn free_space_text(free: Option<u64>) -> String {
    match free {
        Some(bytes) => format_file_size(bytes),
        None => "?".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn sizes_are_in_binary_units_within_eight_cells() {
        assert_eq!(format_file_size(48), "48 B");
        assert_eq!(format_file_size(1023), "1023 B");
        assert_eq!(format_file_size(1536), "1.5 KiB");
        assert_eq!(format_file_size(3_000), "2.9 KiB");
        assert_eq!(format_file_size(1_048_575), "1024 KiB");
        assert_eq!(format_file_size(5 * 1_048_576), "5.0 MiB");
        assert_eq!(format_file_size(300 * 1_048_576), "300 MiB");
        assert_eq!(format_file_size(3 << 30), "3.0 GiB");
        assert_eq!(format_file_size(u64::MAX), "16.0 EiB");
        assert_eq!(format_file_size(102_399), "100 KiB", "not 100.0 KiB");
        for exp in 0..64 {
            assert!(format_file_size((1u64 << exp) - 1).len() <= 8);
        }
    }

    #[test]
    fn test_build_panel_title_git() {
        let mut panel = PanelState::new(PathBuf::from("/test/repo"));
        let mut settings = Settings {
            git_enabled: true,
            ..Default::default()
        };

        let title_no_git = build_panel_title(&panel, &settings);
        assert!(!title_no_git.contains("[git:"));

        panel.git_branch = Some("feature-xyz".to_string());
        let title_with_git = build_panel_title(&panel, &settings);
        assert!(title_with_git.contains("[git: feature-xyz]"));

        settings.git_enabled = false;
        let title_disabled = build_panel_title(&panel, &settings);
        assert!(!title_disabled.contains("[git:"));
    }

    #[test]
    fn title_shows_the_panel_filter_while_it_is_set() {
        let mut panel = PanelState::new(PathBuf::from("/test/pics"));
        let settings = Settings::default();
        assert!(!build_panel_title(&panel, &settings).contains("*.jpg"));

        panel.filter_mask = Some("*.jpg".to_string());
        let title = build_panel_title(&panel, &settings);
        let badge = t("panel_filter_badge").replace("{}", "*.jpg");
        assert!(title.contains(&badge), "{title}");
    }

    #[test]
    fn title_shows_the_quick_filter_while_it_is_set() {
        let mut panel = PanelState::new(PathBuf::from("/test/pics"));
        let settings = Settings::default();
        let badge = t("panel_quick_filter_badge").replace("{}", "img");
        assert!(!build_panel_title(&panel, &settings).contains(&badge));
        panel.quick_filter_mask = Some("img".to_string());
        let title = build_panel_title(&panel, &settings);
        assert!(title.contains(&badge), "{title}");
    }

    #[test]
    fn a_long_path_gives_way_to_the_title_badges() {
        let mut panel = PanelState::new(PathBuf::from("/a/very/long/path/to/some/pictures"));
        panel.filter_mask = Some("*.jpg".to_string());
        let settings = Settings::default();
        let title = fit_panel_title(&panel, &settings, 40);
        assert_eq!(display_width(&title), 40, "{title}");
        assert!(title.starts_with(" …"), "{title}");
        assert!(title.contains("/pictures"), "{title}");
        assert!(title.contains("*.jpg"), "{title}");
        // A title that fits is left alone.
        let wide = fit_panel_title(&panel, &settings, 200);
        assert_eq!(wide, build_panel_title(&panel, &settings));
    }

    #[test]
    fn a_long_branch_name_gives_way_to_the_view_mode() {
        let mut panel = PanelState::new(PathBuf::from("/home/user/projects/repo"));
        panel.git_branch = Some("feature/a-very-long-branch-name-for-testing".to_string());
        let settings = Settings {
            git_enabled: true,
            ..Default::default()
        };
        let mode = format!("[{}", t("panel_mode_full"));
        let title = fit_panel_title(&panel, &settings, 40);
        assert_eq!(display_width(&title), 40, "{title}");
        assert!(title.contains(&mode), "{title}");
        assert!(title.contains("[git: feature/"), "{title}");
        assert!(title.contains("…]"), "{title}");
        // With room, the branch is whole and only the path is cut.
        let title = fit_panel_title(&panel, &settings, 72);
        assert!(
            title.contains("[git: feature/a-very-long-branch-name-for-testing]"),
            "{title}"
        );
        assert!(title.contains(&mode), "{title}");
    }

    fn entry(name: &str, is_dir: bool) -> FileEntry {
        FileEntry {
            name: name.into(),
            is_dir,
            ..Default::default()
        }
    }

    #[test]
    fn test_entry_display_name_git_status() {
        assert_eq!(
            entry_display_name(&entry("file.txt", false), None, true),
            "file.txt"
        );
        assert_eq!(
            entry_display_name(&entry("file.txt", false), Some("M"), true),
            "[M] file.txt"
        );
        assert_eq!(
            entry_display_name(&entry("sub", true), Some("?"), true),
            "[?] /sub"
        );
        assert_eq!(entry_display_name(&entry("..", true), None, true), "..");
    }

    /// Links are told apart as in Midnight Commander: `~` to a folder, `@`
    /// to a file, `!` when the target is missing.
    #[test]
    fn links_and_broken_links_have_their_own_mark() {
        let link = |is_dir, broken_link| FileEntry {
            is_symlink: true,
            broken_link,
            ..entry("l", is_dir)
        };
        assert_eq!(entry_display_name(&link(true, false), None, true), "~l");
        assert_eq!(entry_display_name(&link(false, false), None, true), "@l");
        assert_eq!(entry_display_name(&link(false, true), None, true), "!l");
        assert_eq!(
            entry_display_name(&link(false, false), Some("M"), true),
            "[M] @l"
        );
        let fifo = FileEntry {
            name: "p".into(),
            special: Some(crate::fs::special::SpecialKind::Fifo),
            ..Default::default()
        };
        assert_eq!(entry_display_name(&fifo, None, true), "|p");
        assert_eq!(entry_display_name(&fifo, None, false), "p");
    }

    #[test]
    fn entry_size_text_uses_computed_folder_sizes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub/f"), [0u8; 10]).unwrap();
        let mut panel = PanelState::new(dir.path().to_path_buf());
        let folder = FileEntry {
            name: "sub".into(),
            path: dir.path().join("sub"),
            size: 0,
            is_dir: true,
            is_symlink: false,
            modified: None,
            ..Default::default()
        };
        panel.entries = vec![folder.clone()];
        assert_eq!(entry_size_text(&panel, &folder), None);
        panel.calculate_dir_sizes(std::slice::from_ref(&folder.path));
        panel.dir_sizes.poll();
        assert_eq!(entry_size_text(&panel, &folder).as_deref(), Some("10 B"));
    }

    /// A measured folder without a byte (empty, or only empty files) keeps
    /// its folder label instead of "0 B".
    #[test]
    fn a_folder_of_no_bytes_keeps_its_folder_label() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("sub/inner")).unwrap();
        std::fs::write(dir.path().join("sub/inner/empty.txt"), b"").unwrap();
        let mut panel = PanelState::new(dir.path().to_path_buf());
        let folder = FileEntry {
            name: "sub".into(),
            path: dir.path().join("sub"),
            is_dir: true,
            ..Default::default()
        };
        panel.entries = vec![folder.clone()];
        panel.calculate_dir_sizes(std::slice::from_ref(&folder.path));
        panel.dir_sizes.poll();
        assert!(panel.dir_sizes.get(&folder.path).is_some(), "measured");
        assert_eq!(entry_size_text(&panel, &folder), None);
    }

    #[test]
    fn view_scrolls_only_when_the_cursor_leaves_it() {
        // 100 entries, 10 rows.
        assert_eq!(follow_cursor(0, 9, 10, 100), 0, "cursor still shown");
        assert_eq!(follow_cursor(0, 10, 10, 100), 1, "one row past the end");
        assert_eq!(follow_cursor(20, 25, 10, 100), 20, "moves inside the view");
        assert_eq!(follow_cursor(20, 5, 10, 100), 5, "above the view");
        assert_eq!(
            follow_cursor(95, 99, 10, 100),
            90,
            "no empty rows at the end"
        );
        assert_eq!(follow_cursor(7, 0, 10, 3), 0, "short lists start at 0");
        assert_eq!(follow_cursor(3, 3, 0, 10), 3, "zero height");
    }
}

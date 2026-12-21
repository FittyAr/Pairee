//! Lines of the file information (Ctrl+L): the entry under the cursor
//! (kind, size, date as the panel shows it, permissions, owner and group
//! on the local disk), then the folder (counts, total, free space).

use crate::app::state::AppState;
use crate::config::localization::t;
use crate::fs::FileEntry;
use crate::ui::panel::helpers::{format_date, format_file_size};
use unicode_width::UnicodeWidthStr;

/// Localization keys of the labels, indexed by the constants below.
const INFO_LABELS: [&str; 13] = [
    "info_panel_name",
    "info_panel_type",
    "info_panel_size",
    "info_panel_modified",
    "info_panel_permissions",
    "info_panel_owner",
    "info_panel_group",
    "info_panel_path",
    "info_panel_dir",
    "info_panel_files",
    "info_panel_folders",
    "info_panel_total",
    "info_panel_free",
];
const NAME: usize = 0;
const KIND: usize = 1;
const SIZE: usize = 2;
const MODIFIED: usize = 3;
const PERMISSIONS: usize = 4;
const OWNER: usize = 5;
const GROUP: usize = 6;
const PATH: usize = 7;
const DIR: usize = 8;
const FILES: usize = 9;
const FOLDERS: usize = 10;
const TOTAL: usize = 11;
const FREE: usize = 12;

/// Where the lines are shown, for the last line (how to close them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoPlace {
    /// A window: Enter, Esc or the key that opened it close it.
    Window,
    /// The passive panel: the key that opened it hides it.
    Panel,
}

/// Lines of the file information; `toggle_key`, the key that opens it, is
/// named as closing it too.
pub fn build_info_panel_lines(
    state: &AppState,
    toggle_key: Option<&str>,
    place: InfoPlace,
) -> Vec<String> {
    let panel = state.get_active_panel();
    let labels: Vec<String> = INFO_LABELS.iter().map(|key| t(key)).collect();
    let width = labels.iter().map(|l| l.width()).max().unwrap_or(0);
    let row = |label: usize, value: String| {
        let name = &labels[label];
        format!("{name}{} : {value}", " ".repeat(width - name.width()))
    };
    let continuation = |value: String| format!("{} : {value}", " ".repeat(width));
    let mut lines = Vec::new();

    if let Some(entry) = panel.entries.get(panel.cursor_index) {
        lines.push(row(NAME, entry.name.clone()));
        lines.push(row(KIND, kind_text(entry)));
        if !entry.is_dir {
            lines.push(row(
                SIZE,
                t("info_panel_bytes").replacen("{}", &entry.size.to_string(), 1),
            ));
            if entry.size >= 1024 {
                lines.push(continuation(format_file_size(entry.size)));
            }
        }
        if entry.modified.is_some() {
            lines.push(row(MODIFIED, format_date(entry.modified)));
        }
        // The local disk tells permissions and owners cheaply.
        if panel.source.is_local() && entry.name != ".." {
            let access = cached_access(&entry.path);
            let labelled = [
                (PERMISSIONS, access.mode),
                (OWNER, access.owner),
                (GROUP, access.group),
            ];
            for (label, value) in labelled {
                if let Some(value) = value {
                    lines.push(row(label, value));
                }
            }
        }
        lines.push(String::new());
        lines.push(row(PATH, crate::fs::display_path(&entry.path)));
    }

    lines.push(String::new());
    lines.push(row(DIR, panel.path_text()));
    let (total_files, total_dirs, total_size) = panel.entry_totals();
    lines.push(row(FILES, total_files.to_string()));
    lines.push(row(FOLDERS, total_dirs.to_string()));
    lines.push(row(TOTAL, format_file_size(total_size)));
    if let Some(free) = panel.free_space {
        lines.push(row(FREE, format_file_size(free)));
    }
    lines.push(String::new());
    lines.push(match (place, toggle_key) {
        (InfoPlace::Window, Some(key)) => t("info_panel_close_key").replace("{}", key),
        (InfoPlace::Window, None) => t("info_panel_close"),
        (InfoPlace::Panel, Some(key)) => t("info_panel_hide_key").replace("{}", key),
        (InfoPlace::Panel, None) => String::new(),
    });
    lines
}

/// Permissions, owner and group of a local entry.
#[derive(Debug, Clone, Default)]
struct Access {
    mode: Option<String>,
    owner: Option<String>,
    group: Option<String>,
}

/// How long the access of the entry shown is reused: the lines are built
/// on every frame, the disk (and the user database) is read at most this
/// often.
const ACCESS_TTL: std::time::Duration = std::time::Duration::from_secs(2);

thread_local! {
    static ACCESS: std::cell::RefCell<Option<(std::path::PathBuf, std::time::Instant, Access)>> =
        const { std::cell::RefCell::new(None) };
}

/// [`Access`] of `path`, read again only for another path or once
/// [`ACCESS_TTL`] has passed.
fn cached_access(path: &std::path::Path) -> Access {
    ACCESS.with_borrow_mut(|cache| {
        if let Some((cached, at, access)) = cache.as_ref()
            && cached == path
            && at.elapsed() < ACCESS_TTL
        {
            return access.clone();
        }
        let access = std::fs::symlink_metadata(path)
            .map(|meta| Access {
                mode: crate::fs::attrs::mode_text_of(&meta),
                owner: crate::fs::attrs::owner_of(&meta),
                group: crate::fs::attrs::group_of(&meta),
            })
            .unwrap_or_default();
        *cache = Some((
            path.to_path_buf(),
            std::time::Instant::now(),
            access.clone(),
        ));
        access
    })
}

/// Folder, link, special file or file.
fn kind_text(entry: &FileEntry) -> String {
    use crate::fs::special::SpecialKind;
    let key = match (entry.is_dir, entry.is_symlink, entry.special) {
        (_, true, _) => "info_panel_link",
        (true, false, _) => "info_panel_directory",
        (false, false, Some(SpecialKind::Fifo)) => "info_panel_fifo",
        (false, false, Some(SpecialKind::Socket)) => "info_panel_socket",
        (false, false, Some(SpecialKind::Device)) => "info_panel_device",
        (false, false, None) => "info_panel_file",
    };
    t(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn info_panel_labels_come_from_the_translations_and_align() {
        let state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        let lines = build_info_panel_lines(&state, None, InfoPlace::Window);
        let dir = lines
            .iter()
            .find(|l| l.contains(&t("info_panel_dir")))
            .unwrap();
        let total = lines
            .iter()
            .find(|l| l.contains(&t("info_panel_total")))
            .unwrap();
        assert_eq!(dir.find(" : "), total.find(" : "), "colons line up");
        assert_eq!(lines.last().unwrap(), &t("info_panel_close"));
    }

    #[test]
    fn sizes_use_the_units_of_the_panel() {
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        let entry = |name: &str, size| crate::fs::entry::FileEntry {
            name: name.into(),
            path: PathBuf::from(name),
            size,
            ..Default::default()
        };
        let panel = state.get_active_panel_mut();
        panel.entries = vec![entry("small", 48)];
        panel.cursor_index = 0;
        let lines = build_info_panel_lines(&state, None, InfoPlace::Window);
        let total = lines
            .iter()
            .find(|l| l.contains(&t("info_panel_total")))
            .unwrap();
        assert!(total.ends_with(" : 48 B"), "{total}");

        let panel = state.get_active_panel_mut();
        panel.entries = vec![entry("big", 3 * 1_048_576)];
        let lines = build_info_panel_lines(&state, None, InfoPlace::Window);
        assert!(lines.iter().any(|l| l.ends_with(" : 3.0 MiB")), "{lines:?}");
        assert!(
            !lines.iter().any(|l| l.contains("KB") || l.contains(" MB")),
            "{lines:?}"
        );
    }

    /// A local file shows its permissions, owner and group, and the date
    /// as the panel writes it.
    #[cfg(unix)]
    #[test]
    fn a_local_file_shows_its_permissions_and_owner() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.txt");
        std::fs::write(&path, b"x").unwrap();
        let mut state = AppState::new(dir.path().to_path_buf(), dir.path().to_path_buf());
        let meta = std::fs::metadata(&path).unwrap();
        let panel = state.get_active_panel_mut();
        panel.entries = vec![crate::fs::entry::FileEntry {
            name: "f.txt".into(),
            path: path.clone(),
            size: 1,
            modified: meta.modified().ok(),
            ..Default::default()
        }];
        let lines = build_info_panel_lines(&state, Some("Ctrl+L"), InfoPlace::Panel);
        let has = |label: &str| lines.iter().any(|l| l.starts_with(&t(label)));
        assert!(
            has("info_panel_permissions") && has("info_panel_owner") && has("info_panel_group")
        );
        let date = format_date(meta.modified().ok());
        assert!(lines.iter().any(|l| l.ends_with(&date)), "{lines:?}");
        assert_eq!(
            lines.last().unwrap(),
            &t("info_panel_hide_key").replace("{}", "Ctrl+L")
        );
    }
}

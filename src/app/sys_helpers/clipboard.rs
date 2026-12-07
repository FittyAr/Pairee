//! System clipboard via `arboard` (replaces shelling out to clip/xclip/wl-copy).
//!
//! Pairee keeps one clipboard for its whole run. On X11 (and Wayland through
//! Xwayland) copied text is not stored by the system: the copying program
//! owns it and hands it to whoever pastes, and `arboard` serves it only while
//! a `Clipboard` exists. Dropping the last one passes the text to a clipboard
//! manager, or loses it when none runs, so a `Clipboard` made and dropped per
//! copy left nothing to paste. The kept one serves each copy until another
//! program replaces it; [`release`] hands it over when Pairee exits.

use crate::app::state::PanelState;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The clipboard kept for the whole run (opened on first use).
static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

/// Runs `op` on the kept clipboard, opening it on first use. A clipboard
/// whose connection broke (the X server restarted) is opened again once.
fn with_clipboard<T>(
    op: impl Fn(&mut arboard::Clipboard) -> Result<T, arboard::Error>,
) -> Result<T, String> {
    let mut kept = CLIPBOARD.lock().unwrap_or_else(PoisonError::into_inner);
    let mut retried = false;
    loop {
        let clipboard = match kept.as_mut() {
            Some(clipboard) => clipboard,
            None => kept.insert(arboard::Clipboard::new().map_err(|e| e.to_string())?),
        };
        match op(clipboard) {
            Err(arboard::Error::Unknown { .. }) if !retried => {
                retried = true;
                *kept = None;
            }
            result => return result.map_err(|e| e.to_string()),
        }
    }
}

/// Set the OS clipboard to `text`.
///
/// Returns `Err` when the session has no clipboard (headless CI, missing
/// Wayland/X11) so callers can show an error instead of failing silently.
pub fn set_text(text: &str) -> Result<(), String> {
    with_clipboard(|clipboard| clipboard.set_text(text))
}

/// Read text from the OS clipboard.
///
/// Returns `Err` when the session has no clipboard (headless CI, missing
/// Wayland/X11) or if the clipboard does not contain valid text.
pub fn get_text() -> Result<String, String> {
    with_clipboard(arboard::Clipboard::get_text)
}

/// Lets go of the kept clipboard when Pairee exits; on X11 its text goes to
/// the clipboard manager, if one runs, so it can still be pasted.
pub fn release() {
    CLIPBOARD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
}

/// Paths that Copy Path should put on the clipboard.
///
/// Tagged files keep `selection_order`. Otherwise the hovered entry is used
/// (same as other file ops). If nothing is targetable (`..` / empty panel),
/// the panel's current directory is copied.
pub fn paths_to_copy(panel: &PanelState) -> Vec<PathBuf> {
    if !panel.selected_paths.is_empty() {
        let ordered: Vec<PathBuf> = panel
            .selection_order
            .iter()
            .filter(|p| panel.selected_paths.contains(*p))
            .cloned()
            .collect();
        if !ordered.is_empty() {
            return ordered;
        }
        let mut paths: Vec<PathBuf> = panel.selected_paths.iter().cloned().collect();
        paths.sort();
        return paths;
    }
    let targeted = panel.get_targeted_paths();
    if targeted.is_empty() {
        vec![panel.current_path.clone()]
    } else {
        targeted
    }
}

/// Join paths with newlines for a single clipboard payload.
pub fn format_paths(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|p| Path::display(p).to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::FileEntry;

    fn entry(name: &str, path: &str) -> FileEntry {
        FileEntry {
            name: name.into(),
            path: PathBuf::from(path),
            size: 0,
            is_dir: false,
            is_symlink: false,
            modified: None,
            ..Default::default()
        }
    }

    #[test]
    fn format_paths_joins_with_newlines() {
        let paths = vec![PathBuf::from("a/b"), PathBuf::from("c")];
        assert_eq!(
            format_paths(&paths),
            format!(
                "{}\n{}",
                PathBuf::from("a/b").display(),
                PathBuf::from("c").display()
            )
        );
    }

    #[test]
    fn format_paths_empty_is_empty() {
        assert!(format_paths(&[]).is_empty());
    }

    #[test]
    fn paths_to_copy_uses_hovered_file() {
        let mut panel = PanelState::new(PathBuf::from("/tmp"));
        panel.entries = vec![
            entry("..", "/"),
            entry("a.rs", "/tmp/a.rs"),
            entry("b.rs", "/tmp/b.rs"),
        ];
        panel.cursor_index = 1;
        assert_eq!(paths_to_copy(&panel), vec![PathBuf::from("/tmp/a.rs")]);
    }

    #[test]
    fn paths_to_copy_falls_back_to_cwd_on_dotdot() {
        let mut panel = PanelState::new(PathBuf::from("/tmp"));
        panel.entries = vec![entry("..", "/")];
        panel.cursor_index = 0;
        assert_eq!(paths_to_copy(&panel), vec![PathBuf::from("/tmp")]);
    }

    #[test]
    fn paths_to_copy_keeps_selection_order() {
        let mut panel = PanelState::new(PathBuf::from("/tmp"));
        panel.entries = vec![
            entry("a.rs", "/tmp/a.rs"),
            entry("b.rs", "/tmp/b.rs"),
            entry("c.rs", "/tmp/c.rs"),
        ];
        panel.selected_paths.insert(PathBuf::from("/tmp/c.rs"));
        panel.selected_paths.insert(PathBuf::from("/tmp/a.rs"));
        panel.selection_order = vec![PathBuf::from("/tmp/c.rs"), PathBuf::from("/tmp/a.rs")];
        assert_eq!(
            paths_to_copy(&panel),
            vec![PathBuf::from("/tmp/c.rs"), PathBuf::from("/tmp/a.rs")]
        );
    }

    /// The clipboard tests take turns: each copies and reads back.
    static TURN: Mutex<()> = Mutex::new(());

    #[test]
    fn test_clipboard_set_and_get() {
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        // What the user had copied goes back once the test is done.
        let before = get_text().ok();
        if let Ok(()) = set_text("test_clipboard_content_123") {
            let got = get_text().unwrap();
            assert_eq!(got, "test_clipboard_content_123");
        }
        if let Some(before) = before {
            let _ = set_text(&before);
        }
    }

    /// A copy keeps the clipboard open: on X11 the copied text lives only
    /// as long as it does.
    #[test]
    fn the_clipboard_stays_open_after_a_copy() {
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let before = get_text().ok();
        if set_text("pairee clipboard check").is_err() {
            return; // No clipboard in this session.
        }
        let open = CLIPBOARD
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some();
        if let Some(before) = before {
            let _ = set_text(&before);
        }
        assert!(open, "the clipboard was closed right after the copy");
    }

    /// Another program can paste what was copied (X11 with `xclip` only).
    #[cfg(target_os = "linux")]
    #[test]
    fn another_program_pastes_the_copied_text() {
        let xclip = |args: &[&str]| {
            std::process::Command::new("xclip")
                .args(args)
                .stdin(std::process::Stdio::null())
                .output()
        };
        if std::env::var_os("DISPLAY").is_none() || xclip(&["-version"]).is_err() {
            return;
        }
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let before = get_text().ok();
        set_text("pairee clipboard check").unwrap();
        let pasted = xclip(&["-selection", "clipboard", "-o"]).unwrap();
        if let Some(before) = before {
            let _ = set_text(&before);
        }
        assert_eq!(
            String::from_utf8_lossy(&pasted.stdout),
            "pairee clipboard check"
        );
    }
}

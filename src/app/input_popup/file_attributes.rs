use crate::app::context::AppContext;
use crate::app::state::popup::FileAttributesDialog;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::app::state::{AppState, PopupType};
use crate::config::localization::t;
use crate::fs::attrs::AttrChange;
use crate::fs::vfs::PanelSource;
use crate::keybindings::Action;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;

/// Longest octal mode accepted (e.g. `0755`).
const MODE_DIGITS: usize = 4;
/// Shortest mode saved: owner, group and others (e.g. `644`).
const MIN_MODE_DIGITS: usize = 3;

/// What `Enter` does with the typed mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypedMode {
    /// Leave the mode alone: the field is empty or as the dialog opened.
    Keep,
    /// Set this mode.
    Set(u32),
    /// Not a whole mode (`6` of a `689` whose `8` and `9` were refused):
    /// nothing is saved.
    Incomplete,
}

/// Reads the mode field; `was` is what it showed when the dialog opened.
fn typed_mode(input: &str, was: &str) -> TypedMode {
    if input.is_empty() || input == was {
        return TypedMode::Keep;
    }
    if !(MIN_MODE_DIGITS..=MODE_DIGITS).contains(&input.len()) {
        return TypedMode::Incomplete;
    }
    u32::from_str_radix(input, 8).map_or(TypedMode::Incomplete, TypedMode::Set)
}

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(FileAttributesDialog {
        attrs,
        mode_input,
        mode_was,
        readonly_was,
        notice,
    }) = state.dialogs.top_mut_as::<FileAttributesDialog>()
    else {
        return Err(());
    };
    // A notice answers the key that caused it; the next key clears it.
    *notice = None;
    match key.code {
        KeyCode::Esc => state.dialogs.clear(),
        KeyCode::Char(c) if c.is_digit(8) => {
            if mode_input.len() < MODE_DIGITS {
                mode_input.push(c);
            } else {
                *notice = Some(t("attrs_mode_too_long"));
            }
        }
        KeyCode::Backspace => {
            mode_input.pop();
        }
        KeyCode::Char('r' | 'R' | ' ') => attrs.readonly = !attrs.readonly,
        // Any other character in the mode field (`8`, `9`, a letter) is
        // refused out loud instead of dropped.
        KeyCode::Char(c)
            if !key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
            *notice = Some(t("attrs_mode_not_octal").replacen("{}", &c.to_string(), 1));
        }
        KeyCode::Enter => {
            let mode = match typed_mode(mode_input, mode_was) {
                TypedMode::Keep => None,
                TypedMode::Set(mode) => Some(mode),
                TypedMode::Incomplete => {
                    *notice = Some(t("attrs_mode_incomplete"));
                    return Ok(None);
                }
            };
            let change = AttrChange {
                mode,
                readonly: (attrs.readonly != *readonly_was).then_some(attrs.readonly),
            };
            let path = attrs.path.clone();
            let source = attrs.source.clone();
            state.dialogs.clear();
            apply(state, context, source, path, change);
        }
        _ => {}
    }
    Ok(None)
}

/// Sets the octal mode (when typed) and the read-only flag through the
/// entry's source: at once on the local disk, in the background on SFTP.
fn apply(
    state: &mut AppState,
    context: &AppContext,
    source: PanelSource,
    path: PathBuf,
    change: AttrChange,
) {
    let vfs = source.vfs();
    if !source.is_local() {
        state.start_vfs_op(move || vfs.set_attributes(&path, change));
        return;
    }
    match vfs.set_attributes(&path, change) {
        Ok(()) => state.refresh_both_panels(context.config.settings.show_hidden),
        Err(e) => state.dialogs.replace(PopupType::error(e.to_string())),
    }
}

impl Dialog for FileAttributesDialog {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// QA-18: saving with the mode as it opened, or with the field empty,
    /// leaves the mode alone.
    #[test]
    fn an_untouched_or_empty_field_keeps_the_mode() {
        assert_eq!(typed_mode("644", "644"), TypedMode::Keep);
        assert_eq!(typed_mode("", "644"), TypedMode::Keep);
    }

    #[test]
    fn three_or_four_digits_set_the_mode() {
        assert_eq!(typed_mode("600", "644"), TypedMode::Set(0o600));
        assert_eq!(typed_mode("0755", "644"), TypedMode::Set(0o755));
        assert_eq!(typed_mode("4755", "755"), TypedMode::Set(0o4755));
    }

    /// QC-04: `689` left `6` in the field (8 and 9 are refused) and saving
    /// it set mode `006`; a mode shorter than three digits is not saved.
    #[test]
    fn a_short_mode_is_not_saved() {
        assert_eq!(typed_mode("6", "644"), TypedMode::Incomplete);
        assert_eq!(typed_mode("64", "644"), TypedMode::Incomplete);
        assert_eq!(typed_mode("64755", "644"), TypedMode::Incomplete);
    }

    #[cfg(unix)]
    mod dialog {
        use super::super::handle;
        use crate::app::context::AppContext;
        use crate::app::state::popup::FileAttributesDialog;
        use crate::app::state::{AppState, FileAttrsSnapshot, PopupType};
        use crate::config::AppConfig;
        use crate::fs::vfs::PanelSource;
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        use std::os::unix::fs::PermissionsExt;
        use std::path::Path;

        fn open(state: &mut AppState, path: &Path) {
            state
                .dialogs
                .replace(PopupType::FileAttributesDialog(FileAttributesDialog {
                    attrs: FileAttrsSnapshot {
                        source: PanelSource::Local,
                        path: path.to_path_buf(),
                        readonly: false,
                        size: 0,
                        modified: None,
                        created: None,
                        owner: String::new(),
                        nlinks: 1,
                    },
                    mode_input: "644".into(),
                    mode_was: "644".into(),
                    readonly_was: false,
                    notice: None,
                }));
        }

        fn press(state: &mut AppState, context: &mut AppContext, code: KeyCode) {
            handle(state, KeyEvent::new(code, KeyModifiers::NONE), context).unwrap();
        }

        fn dialog(state: &mut AppState) -> Option<FileAttributesDialog> {
            state
                .dialogs
                .top_mut_as::<FileAttributesDialog>()
                .map(|d| d.clone())
        }

        fn mode_of(path: &Path) -> u32 {
            std::fs::metadata(path).unwrap().permissions().mode() & 0o7777
        }

        /// QC-04: typing `689` refuses `8` and `9` with a notice, and
        /// `Enter` with the `6` left neither saves `006` nor closes.
        #[test]
        fn digits_that_are_not_octal_are_refused_out_loud() {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("a.txt");
            std::fs::write(&path, "x").unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            let mut context = AppContext::new(AppConfig::default());
            let mut state = AppState::new(dir.path().into(), dir.path().into());
            open(&mut state, &path);

            for _ in 0..3 {
                press(&mut state, &mut context, KeyCode::Backspace);
            }
            press(&mut state, &mut context, KeyCode::Char('6'));
            press(&mut state, &mut context, KeyCode::Char('8'));
            let shown = dialog(&mut state).unwrap();
            assert_eq!(shown.mode_input, "6");
            assert!(shown.notice.as_deref().is_some_and(|n| n.contains('8')));
            press(&mut state, &mut context, KeyCode::Char('9'));

            press(&mut state, &mut context, KeyCode::Enter);
            let shown = dialog(&mut state).expect("the dialog stays open");
            assert!(shown.notice.is_some());
            assert_eq!(mode_of(&path), 0o644, "nothing was saved");

            // Completing the mode clears the notice and saves it.
            press(&mut state, &mut context, KeyCode::Char('0'));
            assert!(dialog(&mut state).unwrap().notice.is_none());
            press(&mut state, &mut context, KeyCode::Char('0'));
            press(&mut state, &mut context, KeyCode::Enter);
            assert!(dialog(&mut state).is_none());
            assert_eq!(mode_of(&path), 0o600);
        }
    }
}

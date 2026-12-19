use crate::app::context::AppContext;
use crate::app::list_nav::{ListKey, ListKeys, list_key};
use crate::app::state::AppState;
use crate::app::state::popup::DriveSelect;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::keybindings::Action;
use crossterm::event::KeyEvent;

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(DriveSelect {
        panel,
        drives,
        cursor_idx,
        ..
    }) = state.dialogs.top_mut_as::<DriveSelect>()
    else {
        return Err(());
    };
    match list_key(ListKeys::ARROWS, key.code, cursor_idx, drives.len()) {
        ListKey::Moved => {}
        ListKey::Close => state.dialogs.clear(),
        ListKey::Activate(idx) => {
            let panel = *panel;
            if let Some(drive) = drives.get(idx).map(std::path::PathBuf::from) {
                state.panels.side_mut(panel).open_local(drive);
                state.dialogs.clear();
                state.refresh_both_panels(context.config.settings.show_hidden);
            }
        }
        ListKey::Other => return Err(()),
    }
    Ok(None)
}

/// Reads the drives again, keeping the cursor on the drive it was on.
/// Returns `true` when the list changed.
pub(super) fn reread(state: &mut AppState, fresh: Vec<String>) -> bool {
    let Some(DriveSelect {
        drives,
        volumes,
        cursor_idx,
        ..
    }) = state.dialogs.top_mut_as::<DriveSelect>()
    else {
        return false;
    };
    if *drives == fresh {
        return false;
    }
    let current = drives.get(*cursor_idx);
    *cursor_idx = current
        .and_then(|c| fresh.iter().position(|d| d == c))
        .unwrap_or_else(|| (*cursor_idx).min(fresh.len().saturating_sub(1)));
    *volumes = crate::fs::volume::volume_infos(&fresh);
    *drives = fresh;
    true
}

impl Dialog for DriveSelect {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn closes_on_outside_click(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::ActivePanel;

    fn drives(list: &[&str]) -> Vec<String> {
        list.iter().map(|d| d.to_string()).collect()
    }

    #[test]
    fn a_new_drive_shows_and_the_cursor_stays_on_its_drive() {
        let mut state = AppState::new(".".into(), ".".into());
        let mut dialog = DriveSelect::new(ActivePanel::Left, drives(&["/", "/home", "/mnt"]));
        dialog.cursor_idx = 2;
        state.dialogs.replace(dialog);
        assert!(!reread(&mut state, drives(&["/", "/home", "/mnt"])));
        assert!(reread(
            &mut state,
            drives(&["/", "/home", "/media/usb", "/mnt"])
        ));
        let dialog = state.dialogs.top_as::<DriveSelect>().unwrap();
        assert_eq!(dialog.drives[dialog.cursor_idx], "/mnt");
        assert_eq!(dialog.volumes.len(), dialog.drives.len());
        // The drive under the cursor goes: the cursor stays in the list.
        assert!(reread(&mut state, drives(&["/", "/home"])));
        assert_eq!(state.dialogs.top_as::<DriveSelect>().unwrap().cursor_idx, 1);
    }
}

pub mod about;
pub mod apply_command;
pub mod archive_commands;
pub mod color_groups;
pub mod color_list;
pub mod command_palette;
pub mod compress;
pub mod config_dialog;
pub mod confirm_dialogs;
pub mod connection;
pub mod context_menu;
pub mod copy_filter;
pub mod create_link;
pub mod credential;
pub mod delete;
pub mod describe_file;
pub mod diff_view;
pub mod disk_usage;
pub mod dismiss_only;
pub mod drive_select;
pub mod dupes;
pub mod editor;
pub mod extract;
pub mod file_associations;
pub mod file_attributes;
pub mod file_compare;
pub mod file_filter;
pub mod files_highlighting;
pub mod folder_jump;
pub mod folder_shortcuts;
pub mod help;
pub mod history_list;
pub mod hotlist;
pub mod list_keys;
pub mod menu;
pub mod mkdir;
pub mod multi_rename;
pub mod onboarding;
pub mod panel_search;
pub mod plugin_dialogs;
pub mod plugin_menu;
pub mod rename;
pub mod rename_tab;
pub mod screens_menu;
pub mod search;
pub mod select_group;
pub mod shortcuts;
pub mod sort_modes;
pub mod sync_dirs;
pub mod task_list;
pub mod telemetry_consent;
pub mod transfer_panel;
pub mod transfer_prompt;
pub mod tree_view;
pub mod user_menu;
pub mod viewer;

pub mod git_commit_prompt;
pub mod git_confirm_checkout;
pub mod git_new_popups;
pub mod git_panel;
pub mod git_progress;

pub mod update_popup;
pub mod yazi_popup;

use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::keybindings::Action;
use crossterm::event::KeyEvent;

/// How often an open task list or drive list is read again.
pub const LIVE_LIST_PERIOD: std::time::Duration = std::time::Duration::from_secs(2);

/// Reads the task list or drive list on top again every
/// [`LIVE_LIST_PERIOD`], so processes that start or end and drives that
/// are plugged in or mounted show while it is open. Returns `true` when
/// there is something to repaint.
pub fn reread_live_list(state: &mut AppState, now: std::time::Instant) -> bool {
    use crate::app::state::popup::{DriveSelect, TaskListDialog};
    let tasks = state.dialogs.top_as::<TaskListDialog>().is_some();
    let drives = state.dialogs.top_as::<DriveSelect>().is_some();
    if !tasks && !drives {
        state.redraw.live_list_read = None;
        return false;
    }
    match state.redraw.live_list_read {
        Some(at) if now.duration_since(at) >= LIVE_LIST_PERIOD => {}
        Some(_) => return false,
        // Just opened: it was read then.
        None => {
            state.redraw.live_list_read = Some(now);
            return false;
        }
    }
    state.redraw.live_list_read = Some(now);
    if tasks {
        task_list::reload(state);
        true
    } else {
        drive_select::reread(state, crate::app::sys_helpers::get_system_drives())
    }
}

/// Captures keyboard input for active popups.
pub fn handle_popup_input(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    // Pick the handler by reference: the popup itself is never cloned here.
    let handler = state.dialogs.top().ok_or(())?.dialog().key_handler();
    handler(state, key, context)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::PopupType;
    use crate::app::state::popup::TaskListDialog;
    use std::time::{Duration, Instant};

    #[test]
    fn an_open_task_list_is_read_again_every_two_seconds() {
        let mut state = AppState::new(".".into(), ".".into());
        state
            .dialogs
            .replace(PopupType::TaskListDialog(TaskListDialog {
                tasks: Vec::new(),
                cursor_idx: 0,
                filter_query: Default::default(),
                is_filtering: false,
            }));
        let start = Instant::now();
        assert!(!reread_live_list(&mut state, start), "just opened");
        let one = start + Duration::from_secs(1);
        assert!(!reread_live_list(&mut state, one), "not due yet");
        let two = start + LIVE_LIST_PERIOD;
        assert!(reread_live_list(&mut state, two), "due");
        #[cfg(target_os = "linux")]
        {
            let tasks = &state.dialogs.top_as::<TaskListDialog>().unwrap().tasks;
            assert!(tasks.iter().any(|p| p.pid == std::process::id()));
        }
        state.dialogs.clear();
        assert!(!reread_live_list(&mut state, two + LIVE_LIST_PERIOD));
        assert!(state.redraw.live_list_read.is_none(), "closed: clock reset");
    }
}

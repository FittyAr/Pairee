//! Tools, screens, and auxiliary dialog actions for UI settings.

use crate::app::context::AppContext;
use crate::app::state::popup::FileAssociationsDialog;
use crate::app::state::popup::FilePanelFilterPrompt;
use crate::app::state::popup::FolderShortcuts;
use crate::app::state::popup::Hotlist;
use crate::app::state::popup::QuickFilterPrompt;
use crate::app::state::popup::SaveSetupConfirm;
use crate::app::state::popup::ScreensMenu;
use crate::app::state::popup::SearchPrompt;
use crate::app::state::popup::TaskListDialog;
use crate::app::state::popup::TransferPanel;
use crate::app::state::popup::UpdateAvailable;
use crate::app::state::{AppState, PopupType};
use crate::app::sys_helpers::get_process_list;
use crate::app::text_input::TextField;
use crate::config::StateFile;
use crate::config::localization::t;
use crate::keybindings::Action;

pub fn handle_tools_action(
    state: &mut AppState,
    action: &Action,
    context: &mut AppContext,
) -> bool {
    config_action(state, action, context)
        || panel_prompt_action(state, action)
        || screen_action(state, action, context)
}

/// User menu, associations, shortcuts, hotlist and configuration dialogs.
fn config_action(state: &mut AppState, action: &Action, context: &AppContext) -> bool {
    match action {
        Action::EditUserMenu => edit_user_menu(state, context),
        Action::FileAssociations => {
            let config = crate::config::associations::AssociationsConfig::load();
            state
                .dialogs
                .replace(PopupType::FileAssociationsDialog(FileAssociationsDialog {
                    rules: config.rules,
                    cursor_idx: 0,
                    editing_idx: None,
                    editing_field: 0,
                    edit_buffer: Default::default(),
                    original_rule: None,
                }));
        }
        Action::FolderShortcutsConfig => {
            state.dialogs.replace(FolderShortcuts { cursor_idx: 0 });
        }
        Action::Hotlist => {
            let entries = crate::config::bookmarks::BookmarksFile::load().hotlist_entries();
            state.dialogs.replace(Hotlist {
                entries,
                cursor_idx: 0,
            });
        }
        Action::SaveSetup => state.dialogs.replace(SaveSetupConfirm),
        Action::SystemSettings => {
            state.dialogs.replace(PopupType::ConfigurationDialog(
                crate::app::state::ConfigurationDialogState::new(&context.config, 0, 0, true),
            ));
        }
        _ => return false,
    }
    true
}

/// Filters, file search and the task list of the active panel.
fn panel_prompt_action(state: &mut AppState, action: &Action) -> bool {
    let active = state.get_active_panel();
    let popup = match action {
        // The current mask is proposed selected: typing replaces it.
        Action::FilePanelFilter => PopupType::FilePanelFilterPrompt(FilePanelFilterPrompt {
            input: TextField::prefilled(active.filter_mask.clone().unwrap_or_default()),
        }),
        Action::QuickFilter => PopupType::QuickFilterPrompt(QuickFilterPrompt {
            input: active.quick_filter_mask.clone().unwrap_or_default().into(),
        }),
        Action::FindFile => PopupType::SearchPrompt(SearchPrompt {
            search_root: TextField::new(active.current_path.to_string_lossy()),
            panel_folder: active.current_path.clone(),
            query: Default::default(),
            content_query: Default::default(),
            case_sensitive: false,
            search_target: crate::fs::search::SearchTarget::Any,
            // The name comes first; the folder is above it.
            cursor_idx: crate::app::input_popup::search::ROW_NAME,
        }),
        Action::TaskList => PopupType::TaskListDialog(TaskListDialog {
            tasks: get_process_list(),
            cursor_idx: 0,
            filter_query: Default::default(),
            is_filtering: false,
        }),
        _ => return false,
    };
    state.dialogs.replace(popup);
    true
}

/// Screens, key bar modifiers, palettes, updates and the transfer panel.
fn screen_action(state: &mut AppState, action: &Action, context: &AppContext) -> bool {
    match action {
        Action::ScreensList => {
            let cursor_idx = state.screens.active_index();
            state.dialogs.push(ScreensMenu { cursor_idx });
        }
        Action::NextScreen => state.next_screen(),
        Action::PrevScreen => state.prev_screen(),
        Action::VideoMode => state.dialogs.replace(PopupType::info(t("video_mode_hint"))),
        Action::CycleFKeysModifiers => cycle_fkeys_modifiers(state),
        Action::CheckForUpdates => check_for_updates(state),
        Action::ReloadSyntaxDefinitions => {
            crate::app::syntax_reload::reload_syntax_definitions(
                state,
                &context.config.settings,
                true,
            );
        }
        Action::CommandPalette => crate::app::actions::command_palette::open_palette(state),
        Action::WhichKey => crate::app::shortcuts::open(state, context),
        Action::ToggleTransferPanel => toggle_transfer_panel(state),
        _ => return false,
    }
    true
}

/// Commented template written the first time the user menu is edited.
const USER_MENU_TEMPLATE: &str = r#"# Pairee User Custom Commands Menu
#
# Define your own custom commands here.
# Format:
# [commands]
# "Key" = "Command"
#
# Examples:
# "1" = "cargo build"
# "2" = "git status"
# "3" = "echo 'Hello World!'"
# "4" = "systemctl status docker"
#
# Your commands are listed first, then the built-in entries (Refresh, Swap
# panels, Git...); a command with the key of a built-in entry replaces it.
# To list only your commands, put this line at the top of the file:
# show_defaults = false
"#;

/// Opens `usermenu.toml` in the editor, creating it from the template.
fn edit_user_menu(state: &mut AppState, context: &AppContext) {
    let path = crate::config::paths::get_config_dir().join("usermenu.toml");
    if !path.exists()
        && let Err(e) = std::fs::write(&path, USER_MENU_TEMPLATE)
    {
        state.dialogs.replace(PopupType::error(
            t("error_read_usermenu_failed").replace("{}", &e.to_string()),
        ));
        return;
    }
    crate::app::editor::open::open_in_editor(state, path, &context.config.settings);
}

/// Normal → Ctrl → Alt → Shift → Normal.
fn cycle_fkeys_modifiers(state: &mut AppState) {
    use crossterm::event::KeyModifiers as M;
    const CYCLE: [Option<M>; 4] = [None, Some(M::CONTROL), Some(M::ALT), Some(M::SHIFT)];
    let current = CYCLE
        .iter()
        .position(|m| *m == state.key_bar.pinned)
        .unwrap_or(CYCLE.len() - 1);
    state.key_bar.pinned = CYCLE[(current + 1) % CYCLE.len()];
}

/// Shows a known update, or starts a fresh check (dropping the cache).
fn check_for_updates(state: &mut AppState) {
    if let Some(info) = state.update.available.clone() {
        state
            .dialogs
            .replace(PopupType::UpdateAvailable(UpdateAvailable {
                info,
                cursor_idx: 0,
                // A running update shows its progress, not a second "Update now".
                install_progress: state.update.progress.filter(|_| state.update.installing()),
                error: None,
                scroll_y: 0,
            }));
        return;
    }
    crate::update::checker::UpdateChecker::forget_cache();
    let (tx, rx) = tokio::sync::oneshot::channel();
    crate::update::checker::UpdateChecker::check_in_background(tx);
    state.update.check_rx = Some(rx);
    state.update.status = crate::update::UpdateStatus::Checking;
    state.dialogs.replace(PopupType::info(t("update_checking")));
}

/// Expands a hidden/minimized transfer panel, or minimizes an expanded one.
fn toggle_transfer_panel(state: &mut AppState) {
    use crate::app::state::TransferViewMode;
    let Some(ref mut ts) = state.transfer else {
        state
            .dialogs
            .replace(PopupType::info(t("transfer_no_active")));
        return;
    };
    match ts.view_mode {
        TransferViewMode::Hidden | TransferViewMode::Minimized => {
            ts.view_mode = TransferViewMode::Expanded;
            state.dialogs.replace(TransferPanel);
        }
        TransferViewMode::Expanded => {
            ts.view_mode = TransferViewMode::Minimized;
            state.dialogs.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crossterm::event::KeyModifiers as M;

    #[test]
    fn fkey_modifier_cycle_includes_shift() {
        let mut state = AppState::new(".".into(), ".".into());
        let mut context = AppContext::new(AppConfig::default());
        let mut seen = Vec::new();
        for _ in 0..4 {
            handle_tools_action(&mut state, &Action::CycleFKeysModifiers, &mut context);
            seen.push(state.key_bar.pinned);
        }
        assert_eq!(seen, [Some(M::CONTROL), Some(M::ALT), Some(M::SHIFT), None]);
    }
}

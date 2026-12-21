mod git;
pub mod help;
mod plugins;
mod tools;
mod view_sort;

use crate::app::context::AppContext;
use crate::app::state::popup::ConfirmQuit;
use crate::app::state::popup::ContextMenu;
use crate::app::state::popup::InfoPanel;
use crate::app::state::popup::Menu;
use crate::app::state::{AppState, PopupType};
use crate::app::sys_helpers::build_info_panel_lines;
use crate::app::sys_helpers::info_lines::InfoPlace;
use crate::config::localization::t;
use crate::keybindings::Action;

/// Handles UI, settings, and other configuration actions. Returns true if the action was handled.
pub async fn handle_ui_settings_action(
    state: &mut AppState,
    action: &Action,
    context: &mut AppContext,
) -> bool {
    // 1. Help & About
    match action {
        Action::About => {
            help::open_about(state);
            return true;
        }
        Action::Help => {
            help::open_help(state).await;
            return true;
        }
        _ => {}
    }

    // 2. Menus & general app controls, 3. view modes & sorting,
    // 4. auxiliary tools, screens, dialogs
    menu_action(state, action, context)
        || app_control_action(state, action, context)
        || feature_action(state, action, context)
        || view_sort::open_picker(state, action)
        || view_sort::cycle_action(state, action, context)
        || view_sort::handle_view_sort_action(state, action, context)
        || tools::handle_tools_action(state, action, context)
}

/// Menus, the context menu and quitting.
fn menu_action(state: &mut AppState, action: &Action, context: &AppContext) -> bool {
    match action {
        Action::UserMenu => crate::app::input_popup::user_menu::open(state),
        Action::Menu => toggle_main_menu(state, context),
        Action::ContextMenu => open_context_menu(state),
        // An editor with unsaved changes is shown instead of quitting.
        Action::Quit if !state.may_quit() => {}
        Action::Quit => {
            if context.config.settings.confirmations.confirm_quit {
                state.dialogs.replace(ConfirmQuit);
            } else {
                state.should_quit = true;
            }
        }
        _ => return false,
    }
    true
}

/// Hidden files, command line focus, Esc, refresh and the info panel.
fn app_control_action(state: &mut AppState, action: &Action, context: &mut AppContext) -> bool {
    match action {
        Action::ToggleHidden => {
            context.config.settings.show_hidden = !context.config.settings.show_hidden;
            context.config.save_logging();
            state.refresh_both_panels(context.config.settings.show_hidden);
        }
        Action::FocusCli => state.cli.focused = true,
        Action::Unfocus => unfocus(state),
        Action::Refresh => refresh_everything(state, context),
        Action::RereadPanel => {
            state.force_refresh_both_panels(context.config.settings.show_hidden);
        }
        // A hidden passive panel cannot show it: the window does.
        Action::InfoPanel
            if context.config.settings.info_in_passive_panel && passive_visible(state) =>
        {
            let panels = &mut state.panels;
            panels.info_active = !panels.info_active;
            // The passive panel shows one of them at a time.
            if panels.info_active && panels.quick_view_active {
                panels.quick_view_active = false;
                if let Some(PopupType::QuickViewPanel(_)) = state.dialogs.top() {
                    state.dialogs.clear();
                }
            }
        }
        Action::InfoPanel => {
            let key = context.resolver.key_for_action(Action::InfoPanel);
            let lines = build_info_panel_lines(state, key, InfoPlace::Window);
            state.dialogs.replace(InfoPanel {
                title: crate::config::localization::t("info_panel_title"),
                lines,
            });
        }
        _ => return false,
    }
    true
}

/// Refresh (`Ctrl+R`, `Ctrl+L` in the Vi presets): rereads both panels and
/// clears and repaints the whole screen, wiping what an external program
/// may have left on it.
pub(crate) fn refresh_everything(state: &mut AppState, context: &AppContext) {
    state.force_refresh_both_panels(context.config.settings.show_hidden);
    state.redraw.needs_clear = true;
}

/// Git and plugin entry points.
fn feature_action(state: &mut AppState, action: &Action, context: &mut AppContext) -> bool {
    match action {
        Action::OpenGitPanel => git::open_git_panel(state, context),
        Action::GitInit => git::init_repo_action(state, context),
        Action::GitClone => git::clone_repo_prompt_action(state, context),
        Action::PluginMenu => {
            if context.config.settings.plugins_enabled {
                plugins::open_plugin_menu(state, context);
            } else {
                state
                    .dialogs
                    .replace(PopupType::info(t("feature_plugins_disabled")));
            }
            true
        }
        Action::InstallDevPlugin => plugins::install_dev_plugin(state, context),
        _ => false,
    }
}

fn toggle_main_menu(state: &mut AppState, context: &AppContext) {
    if let Some(PopupType::Menu(_)) = state.dialogs.top() {
        state.dialogs.clear();
        return;
    }
    let active_item_idx = context.config.settings.auto_drop_menu.then_some(0);
    state.dialogs.replace(Menu {
        active_menu_idx: 0,
        active_item_idx,
        active_submenu_idx: None,
        active_submenu_item_idx: None,
    });
}

/// Extensions that add "Extract" to the context menu.
const ARCHIVE_EXTENSIONS: [&str; 7] = ["zip", "7z", "rar", "tar", "gz", "bz2", "xz"];

fn open_context_menu(state: &mut AppState) {
    let targets = state.get_active_panel().get_targeted_paths();
    if targets.is_empty() {
        return;
    }
    let has_archive = targets.iter().any(|p| {
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        ARCHIVE_EXTENSIONS.contains(&ext.as_str())
    });
    // Every entry but "Extract", which only archives get.
    let entries = &crate::app::input_popup::context_menu::ITEM_ACTIONS;
    let shown = if has_archive {
        entries.len()
    } else {
        entries.len() - 1
    };
    let items = entries[..shown].iter().map(|(key, _)| t(key)).collect();
    state.dialogs.replace(ContextMenu {
        items,
        cursor_idx: 0,
    });
}

/// Esc: closes dialogs, clears the command line and stops folder size calculations.
/// The panel that is not active is on screen.
fn passive_visible(state: &AppState) -> bool {
    match state.panels.active {
        crate::app::state::ActivePanel::Left => state.panels.right_visible,
        crate::app::state::ActivePanel::Right => state.panels.left_visible,
    }
}

fn unfocus(state: &mut AppState) {
    state.dialogs.clear();
    state.cli.field.clear();
    state.cli.focused = false;
    state.get_active_panel_mut().visual = None;
    state.key_bar.pinned = None;
    for (_, tab) in state.panels.all_tabs_mut() {
        tab.panel.dir_sizes.cancel();
    }
}

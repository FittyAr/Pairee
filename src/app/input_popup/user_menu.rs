use crate::app::context::AppContext;
use crate::app::list_nav::{ListKey, ListKeys, list_key};
use crate::app::state::AppState;
use crate::app::state::popup::{Dialog, KeyHandler, UserMenu, UserMenuItem};
use crate::keybindings::Action;
use crossterm::event::{KeyCode, KeyEvent};

/// Opens the user menu with the items of `usermenu.toml` read now.
pub fn open(state: &mut AppState) {
    state.dialogs.replace(UserMenu {
        cursor_idx: 0,
        items: get_user_menu_items(),
    });
}

/// The built-in entries: key, label, action. They follow the commands of
/// `usermenu.toml` unless it says `show_defaults = false`; a command with
/// the same key replaces the entry.
const DEFAULT_ITEMS: [(&str, &str, Action); 11] = [
    ("1", "user_cmd_refresh", Action::Refresh),
    ("2", "user_cmd_toggle_hidden", Action::ToggleHidden),
    ("3", "user_cmd_swap", Action::SwapPanels),
    ("4", "user_cmd_task_list", Action::TaskList),
    ("5", "user_cmd_git", Action::OpenGitPanel),
    ("6", "user_cmd_mkdir", Action::MkDir),
    ("T", "user_cmd_new_tab", Action::NewTab),
    ("O", "user_cmd_open_in_new_tab", Action::OpenInNewTab),
    ("W", "user_cmd_close_tab", Action::CloseTab),
    ("F", "user_cmd_quick_filter", Action::QuickFilter),
    ("H", "user_cmd_help", Action::Help),
];

fn get_user_menu_items() -> Vec<UserMenuItem> {
    menu_items(crate::app::sys_helpers::load_user_menu())
}

/// The menu for `config`: its commands, then the built-in entries they do
/// not replace, then "Edit user menu".
fn menu_items(config: crate::app::sys_helpers::UserMenuConfig) -> Vec<UserMenuItem> {
    let mut items: Vec<UserMenuItem> = config
        .commands
        .into_iter()
        .map(|(key, command)| UserMenuItem {
            key,
            label: command.clone(),
            command: Some(command),
            action: None,
        })
        .collect();
    if config.show_defaults {
        let taken: Vec<String> = items.iter().map(|it| it.key.to_uppercase()).collect();
        items.extend(
            DEFAULT_ITEMS
                .iter()
                .filter(|(key, ..)| !taken.contains(&key.to_uppercase()))
                .map(|&(key, label, action)| UserMenuItem {
                    key: key.to_string(),
                    label: crate::config::localization::t(label),
                    command: None,
                    action: Some(action),
                }),
        );
    }
    // Always append Edit option at the end
    items.push(UserMenuItem {
        key: "E".to_string(),
        label: crate::ui::hotkey::strip_hotkey(&crate::config::localization::t(
            "menu_edit_user_menu",
        )),
        command: None,
        action: Some(Action::EditUserMenu),
    });
    items
}

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(UserMenu { cursor_idx, items }) = state.dialogs.top_mut_as::<UserMenu>() else {
        return Err(());
    };
    let items = items.clone();
    let chosen = match list_key(ListKeys::ARROWS_VIM, key.code, cursor_idx, items.len()) {
        ListKey::Moved => return Ok(None),
        ListKey::Close => None,
        ListKey::Activate(idx) => items.get(idx),
        // Any other character runs the item with that shortcut key.
        ListKey::Other => match key.code {
            KeyCode::Char(c) => {
                let shortcut = c.to_string().to_uppercase();
                match items.iter().find(|it| it.key.to_uppercase() == shortcut) {
                    Some(item) => Some(item),
                    None => return Ok(None),
                }
            }
            _ => return Err(()),
        },
    };
    state.dialogs.clear();
    match chosen {
        Some(item) => execute_item(state, context, item),
        None => Ok(None),
    }
}

fn execute_item(
    state: &mut AppState,
    context: &mut AppContext,
    item: &UserMenuItem,
) -> Result<Option<Action>, ()> {
    if let Some(act) = item.action {
        // Apply immediate settings checks for defaults
        if act == Action::Refresh {
            crate::app::actions::ui_settings::refresh_everything(state, context);
            return Ok(None);
        } else if act == Action::ToggleHidden {
            context.config.settings.show_hidden = !context.config.settings.show_hidden;
            context.config.save_logging();
            state.refresh_both_panels(context.config.settings.show_hidden);
            return Ok(None);
        } else if act == Action::SwapPanels {
            state.swap_panels();
            return Ok(None);
        }
        return Ok(Some(act));
    }

    if let Some(cmd_template) = &item.command {
        let active_panel = state.get_active_panel();
        let highlighted = active_panel.entries.get(active_panel.cursor_index);
        // Substitute `{f}` (file name) and `{p}` (full path) with
        // shell-quoted values so a filename containing shell
        // metacharacters (`;`, `|`, `$`, `` ` ``, etc.) cannot break out
        // of the surrounding command and execute arbitrary code.
        // `exec::run_in_active_panel` later routes the resulting string
        // through the platform shell, so unquoted substitutions would be
        // a command-injection vector.
        let final_cmd = if let Some(e) = highlighted {
            // Single pass: substituted values are never rescanned, so a
            // name like `;id;{p}` cannot inject a second placeholder. On
            // Windows `%`, `!`, `^`, `&`... in names are caret-escaped.
            crate::shell::expand_placeholders(
                cmd_template,
                &e.name,
                &e.path.to_string_lossy(),
                crate::shell::quote_native,
            )
        } else {
            cmd_template.clone()
        };
        state.pending_custom_command = Some(final_cmd);
        return Ok(None);
    }

    Ok(None)
}

impl Dialog for UserMenu {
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
    use crate::app::sys_helpers::UserMenuConfig;

    fn keys(items: &[UserMenuItem]) -> Vec<String> {
        items.iter().map(|it| it.key.clone()).collect()
    }

    /// Adding `[commands]` keeps the built-in entries (it used to drop all
    /// of them); a command takes the key of an entry it replaces, and
    /// `show_defaults = false` lists only the commands.
    #[test]
    fn commands_join_the_built_in_entries_unless_turned_off() {
        let none = menu_items(UserMenuConfig::parse(""));
        assert_eq!(none.len(), DEFAULT_ITEMS.len() + 1, "defaults and Edit");

        let config = UserMenuConfig::parse("[commands]\nX = \"echo x\"\nh = \"htop\"\n");
        let items = menu_items(config);
        assert_eq!(items[0].command.as_deref(), Some("echo x"));
        assert_eq!(items[1].command.as_deref(), Some("htop"));
        assert_eq!(items.len(), 2 + DEFAULT_ITEMS.len() - 1 + 1);
        assert!(!items.iter().any(|it| it.action == Some(Action::Help)));
        assert!(items.iter().any(|it| it.action == Some(Action::SwapPanels)));

        let only = UserMenuConfig::parse("show_defaults = false\n[commands]\nX = \"echo x\"\n");
        assert_eq!(keys(&menu_items(only)), ["X", "E"]);
    }
}

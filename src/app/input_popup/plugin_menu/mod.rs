use crate::app::context::AppContext;
use crate::app::state::popup::{Dialog, DialogKind, KeyHandler, PluginMenuState};
use crate::app::state::{ActivePanel, AppState, PopupType};
use crate::keybindings::Action;
use crossterm::event::{KeyCode, KeyEvent};

pub mod dev;
pub mod installed;
pub mod registry;
pub mod search;
pub mod settings;
pub mod toast;

/// The Installed rows from local data, with the update badges of `index`.
pub fn reload_installed_plugins(
    context: &AppContext,
    index: Option<&crate::plugin::updater::RegistryIndex>,
) -> Vec<crate::plugin::installed::InstalledPlugin> {
    crate::plugin::installed::installed_rows(
        &crate::plugin::updater::read_lockfile(),
        &context.config.settings.plugins,
        crate::plugin::load_options::effective_secure_mode(&context.config),
        index,
    )
}

/// Reads the Installed rows again (keeping the update badges of the index
/// shown). On the Installed tab the cursor stays on the plugin it was on,
/// or on the same row when that plugin is gone; on the other tabs the
/// cursor belongs to their own list and is left alone.
pub fn refresh_installed(context: &AppContext, menu: &mut PluginMenuState) {
    let selected = menu.installed.get(menu.cursor_idx).map(|p| p.name.clone());
    menu.installed = reload_installed_plugins(context, menu.index.as_ref());
    if menu.active_tab == 0 {
        let last = menu.installed.len().saturating_sub(1);
        menu.cursor_idx = selected
            .and_then(|name| menu.installed.iter().position(|p| p.name == name))
            .unwrap_or(menu.cursor_idx.min(last));
    }
}

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(PopupType::PluginMenu(menu)) = state.dialogs.top_mut() else {
        return Err(());
    };

    if key.code == KeyCode::Esc {
        if menu.editing_query && (menu.active_tab == 1 || menu.active_tab == 2) {
            // Esc from search mode: clear the query and show the full list,
            // still on the plugin that was selected.
            menu.editing_query = false;
            // A cancelled wizard answer (the GitHub token among them) is
            // not kept.
            menu.search_query.clear();
            if menu.active_tab == 1 {
                search::show_all_keeping_selection(
                    &mut menu.registry,
                    &menu.all_registry,
                    &mut menu.cursor_idx,
                );
            }
            menu.dev_wizard_step = 0;
            menu.dev_wizard_data.clear();
        } else {
            state.dialogs.clear();
        }
        return Ok(None);
    }

    if key.code == KeyCode::Tab && !(menu.active_tab == 2 && menu.editing_query) {
        let settings = &context.config.settings;
        menu.active_tab = match menu.active_tab {
            0 => 1,
            1 if settings.plugins_developer_mode => 2,
            _ => 0,
        };
        menu.cursor_idx = usize::from(menu.active_tab == 2 && settings.active_dev_plugin.is_none());
        // Auto-enter edit mode when switching to the Search tab, which
        // needs the registry index.
        menu.editing_query = menu.active_tab == 1;
        if menu.active_tab == 1 {
            registry::load_for_search(menu, context);
        }
        // Back on Installed, show what was installed meanwhile.
        if menu.active_tab == 0 {
            menu.installed = reload_installed_plugins(context, menu.index.as_ref());
        }
        menu.dev_results = String::new();
        menu.dev_wizard_step = 0;
        menu.dev_wizard_data.clear();
        return Ok(None);
    }

    // Ctrl+R (and `r` on the Installed tab) fetches the registry index
    // again: update badges and the Search list.
    let ctrl_r = key.code == KeyCode::Char('r')
        && key
            .modifiers
            .contains(crossterm::event::KeyModifiers::CONTROL);
    let r = matches!(key.code, KeyCode::Char('r' | 'R')) && menu.active_tab == 0;
    if menu.active_tab < 2 && (ctrl_r || r) {
        registry::load_index(menu, context, true);
        return Ok(None);
    }

    let settings_key = matches!(key.code, KeyCode::Char('c' | 'C') | KeyCode::Enter);
    if menu.active_tab == 0 && settings_key {
        if let Some(name) = menu.installed.get(menu.cursor_idx).map(|p| p.name.clone()) {
            settings::open(state, context, &name);
        }
        return Ok(None);
    }

    if menu.active_tab == 0 && installed::ask_uninstall(state, key) {
        return Ok(None);
    }
    let Some(PopupType::PluginMenu(menu)) = state.dialogs.top_mut() else {
        return Err(());
    };
    match menu.active_tab {
        0 => {
            let message = installed::handle_installed(key, context, menu);
            if let Some(message) = message {
                state.dialogs.push(message);
            }
        }
        1 => search::handle_search(
            key,
            installed::registry_trust(context),
            &mut menu.cursor_idx,
            &mut menu.registry,
            &menu.all_registry,
            &mut menu.search_query,
            &mut menu.editing_query,
        ),
        _ => handle_dev_tab(state, key, context),
    }
    Ok(None)
}

/// The developer tab may open dialogs and start jobs, so it works on a copy
/// of the menu that is put back afterwards.
fn handle_dev_tab(state: &mut AppState, key: KeyEvent, context: &mut AppContext) {
    let Some(PopupType::PluginMenu(mut menu)) = state.dialogs.top().cloned() else {
        return;
    };
    let left_path = state.panels.side(ActivePanel::Left).current_path.clone();
    let right_path = state.panels.side(ActivePanel::Right).current_path.clone();
    dev::handle_dev(key, state, context, (&left_path, &right_path), &mut menu);
    // Pull back the live loading fields from the popup state because
    // `handle_dev` may have flipped them (e.g. when starting a new op
    // or when a background update landed).
    // The copy goes back where the manager is, under any dialog the tool
    // opened (it is reopened if the tool closed it).
    let live = state
        .dialogs
        .iter_mut()
        .find_map(<PluginMenuState as DialogKind>::peek_mut);
    if let Some(live) = live {
        menu.dev_loading = live.dev_loading;
        menu.dev_loading_status = std::mem::take(&mut live.dev_loading_status);
        menu.dev_loading_progress = live.dev_loading_progress;
        *live = menu;
    } else {
        state.dialogs.push(PopupType::PluginMenu(menu));
    }
}

impl Dialog for PluginMenuState {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn closes_on_outside_click(&self) -> bool {
        true
    }
}

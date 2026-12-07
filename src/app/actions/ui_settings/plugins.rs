use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::config::localization::t;

/// Opens the Plugin Manager on its Installed tab, built from local data
/// only (the lockfile, the plugins folder and the settings). The registry
/// is not contacted: a recently fetched index adds the update badges and
/// the Search list, otherwise the Search tab or a refresh fetches it.
pub fn open_plugin_menu(state: &mut AppState, context: &mut AppContext) {
    // A registry plugin replaced by hand since startup shows as copied by
    // hand, with its trust reset (see `crate::plugin::source`).
    let resets = crate::plugin::source::reconcile(&mut context.config);
    let mut menu = crate::app::state::PluginMenuState {
        installed: crate::app::input_popup::plugin_menu::reload_installed_plugins(context, None),
        ..Default::default()
    };
    let trust = crate::plugin::updater::RegistryTrust::from_settings(&context.config.settings);
    if let Some(index) = crate::plugin::updater::cached_index(&trust) {
        menu.show_index(index);
    }
    state.dialogs.replace(menu);
    if !resets.is_empty() {
        crate::plugin::manager::toggles::apply(&context.config);
        state
            .dialogs
            .push(crate::app::state::PopupType::warning(resets.join("\n")));
    }
}

pub fn install_dev_plugin(state: &mut AppState, context: &mut AppContext) -> bool {
    if !context.config.settings.plugins_developer_mode {
        return false;
    }
    let active_panel = state.get_active_panel();
    let current_dir = &active_panel.current_path;

    let mut target_dir = current_dir.clone();
    if let Some(entry) = active_panel.entries.get(active_panel.cursor_index)
        && entry.path.is_dir()
        && entry.path.join("manifest.toml").exists()
    {
        target_dir = entry.path.clone();
    }

    if !target_dir.join("manifest.toml").exists() {
        return true;
    }
    let popup = match crate::app::plugin_install::install_local(&target_dir, &|_, _, _| {}) {
        Ok(done) => {
            let text = t("plugin_toast_install_dev_ok")
                .replace("{}", &done.name)
                .replace("{:?}", &format!("{:?}", done.dest));
            match done.trust_reset {
                Some(reset) => {
                    crate::plugin::source::forget_trust(&mut context.config, &done.name);
                    crate::app::state::PopupType::warning(format!("{text}\n{reset}"))
                }
                None => crate::app::state::PopupType::info(text),
            }
        }
        Err(error) => crate::app::state::PopupType::error(format!(
            "{}\n{error}",
            t("plugin_toast_install_dev_failed").replace("{}", &target_dir.to_string_lossy())
        )),
    };
    state.dialogs.replace(popup);
    true
}

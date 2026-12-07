use super::super::DEV_OPT_COUNT;
use super::super::progress::dev_op_running;
use crate::app::context::AppContext;
use crate::app::list_nav::{wrap_next, wrap_prev};
use crate::app::state::{AppState, PluginMenuState};
use crate::config::localization::t;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_navigation_or_enter(
    key: KeyEvent,
    state: &mut AppState,
    context: &mut AppContext,
    menu: &mut PluginMenuState,
    panels: (&std::path::Path, &std::path::Path),
) {
    match key.code {
        // Every row is a stop, the dimmed "new plugin" one too (Enter there
        // says why it is off): skipping it put the cursor one row further
        // than the keys suggest, onto a tool that runs.
        KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('K') => {
            menu.cursor_idx = wrap_prev(menu.cursor_idx.min(DEV_OPT_COUNT - 1), DEV_OPT_COUNT);
        }
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('J') => {
            menu.cursor_idx = wrap_next(menu.cursor_idx.min(DEV_OPT_COUNT - 1), DEV_OPT_COUNT);
        }
        KeyCode::Backspace | KeyCode::Delete | KeyCode::Char('d') | KeyCode::Char('D') => {
            if menu.cursor_idx == 0 && context.config.settings.active_dev_plugin.is_some() {
                context.config.settings.active_dev_plugin = None;
                context.config.save_logging();
                menu.dev_results = t("plugin_dev_deselected");
                menu.installed =
                    super::super::reload_installed_plugins(context, menu.index.as_ref());
            }
        }
        KeyCode::Enter => {
            let plugins_dev_dir =
                std::path::PathBuf::from(context.config.settings.plugins_dev_dir.clone());
            let active_plugin = context.config.settings.active_dev_plugin.clone();

            if dev_op_running(state) {
                menu.dev_results = t("plugin_dev_op_in_progress");
                return;
            }

            match menu.cursor_idx {
                0 => super::super::actions::handle_option_select_active_plugin(
                    context,
                    menu,
                    panels,
                    plugins_dev_dir,
                ),
                1 => super::super::actions::handle_option_init_plugin(active_plugin, menu),
                2 => super::super::actions::handle_option_lint(
                    state,
                    context,
                    &mut menu.dev_results,
                    active_plugin,
                    plugins_dev_dir,
                ),
                3 => super::super::actions::handle_option_package(
                    state,
                    context,
                    &mut menu.dev_results,
                    active_plugin,
                    plugins_dev_dir,
                ),
                4 => super::super::actions::handle_option_install_local(
                    state,
                    context,
                    &mut menu.dev_results,
                    active_plugin,
                    plugins_dev_dir,
                ),
                5 => super::super::actions::handle_option_submit(
                    menu,
                    active_plugin,
                    plugins_dev_dir,
                ),
                6 => super::super::actions::handle_option_open_dev_folder(
                    state,
                    context,
                    &mut menu.dev_results,
                ),
                7 => super::super::actions::handle_option_open_package_folder(
                    state,
                    context,
                    &mut menu.dev_results,
                    active_plugin,
                ),
                8 => super::super::actions::handle_option_open_submit_folder(
                    state,
                    context,
                    &mut menu.dev_results,
                ),
                _ => {}
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crossterm::event::KeyModifiers;

    #[test]
    fn the_arrows_stop_on_the_dimmed_new_plugin_row() {
        let mut context = AppContext::new(AppConfig::default());
        context.config.settings.active_dev_plugin = Some("demo".into());
        let mut state = AppState::new(".".into(), ".".into());
        let mut menu = PluginMenuState::default();
        let here = std::path::Path::new(".");
        let mut press = |code, menu: &mut PluginMenuState| {
            let key = KeyEvent::new(code, KeyModifiers::NONE);
            handle_navigation_or_enter(key, &mut state, &mut context, menu, (here, here));
        };
        press(KeyCode::Down, &mut menu);
        assert_eq!(menu.cursor_idx, 1, "not straight to Lint");
        press(KeyCode::Down, &mut menu);
        press(KeyCode::Up, &mut menu);
        assert_eq!(menu.cursor_idx, 1);
        press(KeyCode::Up, &mut menu);
        press(KeyCode::Up, &mut menu);
        assert_eq!(menu.cursor_idx, DEV_OPT_COUNT - 1, "wraps");
        // Enter on the dimmed row says why it is off and starts nothing.
        menu.cursor_idx = 1;
        press(KeyCode::Enter, &mut menu);
        assert_eq!(menu.dev_results, t("plugin_dev_desc_init_disabled"));
    }
}

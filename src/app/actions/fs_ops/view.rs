use super::helper::command_exists;
use crate::app::context::AppContext;
use crate::app::state::{AppState, PopupType};
use crate::config::localization::t;
use crate::keybindings::Action;
use crate::terminal::TerminalBackend;

pub fn handle(
    state: &mut AppState,
    action: &Action,
    context: &mut AppContext,
    terminal_backend: &mut TerminalBackend,
) -> bool {
    let active = state.get_active_panel();
    // F3 on a folder measures it (Far Manager behaviour).
    if let Some(dir) = active
        .entries
        .get(active.cursor_index)
        .filter(|e| e.is_dir)
        .map(|e| e.path.clone())
    {
        state.get_active_panel_mut().calculate_dir_sizes(&[dir]);
        return true;
    }
    if let Some(entry) = active
        .entries
        .get(active.cursor_index)
        .filter(|e| !e.is_dir)
        .cloned()
    {
        if refuse_broken_link(state, &entry) {
            return true;
        }
        let path = entry.path.clone();
        let entry_name = entry.name.clone();
        state.push_file_view_history(path.clone());

        let rule = crate::config::associations::AssociationsConfig::load()
            .find_rule(&entry_name)
            .cloned();

        let mut ran_external = false;

        // Decide whether we want to use the external command.
        // If viewer_use_external is true:
        //   F3 (Action::View) uses external command.
        //   Alt+F3 (Action::ViewAlt) uses internal viewer.
        // If viewer_use_external is false (default):
        //   F3 (Action::View) uses internal viewer.
        //   Alt+F3 (Action::ViewAlt) uses external command.
        let use_external = match action {
            Action::View => context.config.settings.viewer_use_external,
            Action::ViewAlt => !context.config.settings.viewer_use_external,
            _ => false,
        };

        if use_external && let Some(ref r) = rule {
            let (program, args) = r.resolve_view_cmd(&path);
            if !program.is_empty() && command_exists(&program) {
                ran_external = true;
                if let Err(e) = crate::app::actions::exec::execute_external_program(
                    &path,
                    &program,
                    &args,
                    context,
                    terminal_backend,
                ) {
                    state.dialogs.replace(PopupType::error(format!(
                        "{} {}",
                        t("error_viewer_failed"),
                        e
                    )));
                }
            }
        }

        if !ran_external {
            state.open_viewer(path, &context.config.settings, false);
        }
    }
    true
}

/// A broken link has nothing to show: an error box says so, instead of a
/// viewer whose only line is the read error. Returns whether it did.
pub fn refuse_broken_link(state: &mut AppState, entry: &crate::fs::FileEntry) -> bool {
    if !entry.broken_link {
        return false;
    }
    let message = t("fs_error_broken_link").replacen("{}", &entry.name, 1);
    state.dialogs.replace(PopupType::error(message));
    true
}

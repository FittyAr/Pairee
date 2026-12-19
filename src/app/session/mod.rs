//! Session lifecycle: what the panels show at startup and what is kept on
//! exit. "Save setup" (`config.toml`) only holds the defaults of new
//! panels; the last session (`session.toml`) restores tabs, folders and
//! layout on top of them, and command-line folders win over both.

pub mod capture;
pub mod cwd;
pub mod remote;
pub mod restore;
#[cfg(test)]
mod tests;

use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::config::StateFile;
use crate::config::history::HistoryStore;
use crate::config::session::SessionFile;
use crate::config::settings::Settings;
use std::path::PathBuf;

/// Sets up the panels at startup: "Save setup" defaults, then the last
/// session (when `restore_session` is on), then the command-line folders.
/// Returns the notices to show once the interface is up.
pub fn start(state: &mut AppState, settings: &Settings, cli_paths: &[PathBuf]) -> Vec<String> {
    let session = settings
        .uses_saved_session()
        .then(SessionFile::read)
        .flatten();
    start_with(state, settings, session.as_ref(), cli_paths)
}

/// [`start`] with an already loaded session.
pub fn start_with(
    state: &mut AppState,
    settings: &Settings,
    session: Option<&SessionFile>,
    cli_paths: &[PathBuf],
) -> Vec<String> {
    crate::app::sys_helpers::apply_setup(state, settings);
    // The panels start in the folder Pairee was launched from.
    let launch = state
        .panels
        .tabs(crate::app::state::ActivePanel::Left)
        .active()
        .panel
        .current_path
        .clone();
    let notices = session
        .filter(|_| settings.restore_session)
        .map(|session| restore::restore(state, session, settings))
        .unwrap_or_default();
    restore::apply_start_folders(state, settings, session, &launch);
    restore::apply_start_paths(state, cli_paths);
    notices
}

/// Saves what outlives the run: "Save setup" when `auto_save_setup` is on,
/// the history lists the user keeps, and the session. Returns the folder a
/// shell wrapper should change to.
pub fn persist_on_exit(state: &mut AppState, context: &mut AppContext) -> Option<PathBuf> {
    let settings = &mut context.config.settings;
    if settings.auto_save_setup {
        crate::app::sys_helpers::capture_setup(state, settings);
        context.config.save_logging();
    }
    let settings = &context.config.settings;
    state.history.save(settings);
    // Folder frecency is part of the folders history: kept only with it.
    // Both merge with what other running instances saved meanwhile.
    let saved = if settings.save_folders_history {
        state.frecency.save_visits()
    } else {
        crate::config::frecency::FrecencyStore::forget_saved()
    };
    if let Err(e) = saved {
        log::warn!("Failed to save the folder frecency: {e}");
    }
    if settings.uses_saved_session()
        && let Err(e) = capture::capture(state, &settings.connections).save()
    {
        log::warn!("Failed to save the session: {e}");
    }
    cwd::exit_dir(state.get_active_panel())
}

/// Drops the history categories whose `save_*_history` setting is disabled.
pub fn persisted_history(store: HistoryStore, settings: &Settings) -> HistoryStore {
    store.retain_enabled(
        settings.save_commands_history,
        settings.save_folders_history,
        settings.save_view_and_edit_history,
    )
}

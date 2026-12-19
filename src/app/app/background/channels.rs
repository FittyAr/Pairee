//! Background channel event processors for terminal, remote connections, search, and plugin dev tools.

use crate::app::context::AppContext;
use crate::app::state::popup::{DialogKind, PluginMenuState, SearchResults};
use crate::app::state::{AppState, DevProgress, PopupType, Screen};

/// New output and exits of the terminal screens' processes. A command
/// that ended may have changed files: the panels are read again.
pub fn process_terminal_updates(state: &mut AppState, context: &AppContext) {
    let mut changed = false;
    let mut ended = false;
    for screen in state.screens.iter_mut() {
        if let Screen::Terminal(ts) = screen {
            let was_running = ts.is_running() && ts.vt.is_some();
            changed |= ts.poll();
            ended |= was_running && !ts.is_running();
        }
    }
    if ended {
        state.refresh_both_panels(context.config.settings.show_hidden);
    }
    if changed {
        state.mark_ui_dirty();
    }
}

/// Applies a finished connection from the connection dialog (or of a
/// restored tab, see `session::remote::finish`).
pub fn process_remote_connect_updates(state: &mut AppState, context: &AppContext) {
    let Some((tab, res)) = state.remote_connect.poll() else {
        return;
    };
    let show_hidden = context.config.settings.show_hidden;
    if crate::app::session::remote::finish(state, tab, &res, show_hidden) {
        state.mark_ui_dirty();
        return;
    }
    match res {
        // The tab was closed while connecting: drop the connection.
        Ok(_) if state.panels.find_tab(tab).is_none() => state.dialogs.clear(),
        Ok((conn, start)) => {
            let Some((_, t)) = state.panels.find_tab_mut(tab) else {
                return;
            };
            t.panel.open_remote(conn, start);
            state.dialogs.clear();
            state.refresh_tab(tab, show_hidden, true);
        }
        Err(e) => report_connect_failure(state, &e),
    }
    state.mark_ui_dirty();
}

/// Shows why a connection failed. The connection dialog it was started
/// from stays open under the message (the progress note above it closes),
/// so a wrong field can be fixed and tried again without reopening it.
fn report_connect_failure(state: &mut AppState, error: &anyhow::Error) {
    let message = PopupType::error(format!(
        "{} {}",
        crate::config::localization::t("error_remote_connect_failed"),
        error
    ));
    let from_dialog = state
        .dialogs
        .iter()
        .any(|d| matches!(d, PopupType::ConnectionPrompt(_)));
    if !from_dialog {
        state.dialogs.replace(message);
        return;
    }
    while !matches!(state.dialogs.top(), Some(PopupType::ConnectionPrompt(_))) {
        state.dialogs.pop();
    }
    state.dialogs.push(message);
}

/// Matches of the Find file search shown so far, and its end.
pub fn process_search_updates(state: &mut AppState) {
    let finished = state.search.poll();
    let running = state.search.is_running();
    let natural = state.natural_sort();
    let hits = match finished {
        // Threads report in the order they finish: the finished list is
        // sorted by path, as the panels sort names.
        Some(mut hits) => {
            hits.sort_by(|(a, _), (b, _)| {
                crate::fs::list::compare_names(
                    &a.to_string_lossy(),
                    &b.to_string_lossy(),
                    natural,
                    false,
                )
            });
            hits
        }
        None if running => match state.search.progress() {
            Some(hits) => hits,
            None => return,
        },
        None => return,
    };
    if let Some(SearchResults {
        results, searching, ..
    }) = state.dialogs.top_mut_as::<SearchResults>()
        && (results.len() != hits.len() || !running)
    {
        *results = hits;
        *searching = running;
        state.mark_ui_dirty();
    }
}

/// Progress and the result of a Developer Tools operation, shown in the
/// Plugin Manager. Marks the UI dirty when anything arrived, and while the
/// operation runs so its spinner turns.
pub fn process_dev_progress_updates(state: &mut AppState) {
    let mut changed = false;
    if let Some(rx) = state.plugins.dev_progress_rx.as_mut() {
        let mut latest: Option<DevProgress> = None;
        let mut finished: Option<DevProgress> = None;
        let mut disconnected = false;
        let mut arrived = false;
        loop {
            match rx.try_recv() {
                Ok(update) => {
                    arrived = true;
                    if update.done {
                        finished = Some(update);
                        latest = None;
                    } else {
                        latest = Some(update);
                    }
                }
                Err(tokio::sync::mpsc::error::TryRecvError::Empty) => break,
                Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        if let Some(update) = finished {
            if let Some(menu) = plugin_menu_mut(state) {
                if let Some(err) = update.error {
                    menu.dev_results = err;
                } else if let Some(res) = update.result {
                    menu.dev_results = res;
                }
                menu.dev_loading = false;
                menu.dev_loading_status = String::new();
                menu.dev_loading_progress = None;
            }
        } else if let Some(update) = latest
            && let Some(menu) = plugin_menu_mut(state)
        {
            menu.dev_loading = true;
            menu.dev_loading_status = update.status;
            menu.dev_loading_progress = if let (Some(c), Some(t)) = (update.current, update.total) {
                if t > 0 { Some((c, t)) } else { None }
            } else {
                None
            };
        }
        if disconnected {
            state.plugins.dev_progress_rx = None;
        }
        changed = arrived || disconnected;
    }
    if changed || plugin_menu_loading(state) {
        state.mark_ui_dirty();
    }
}

/// The open Plugin Manager, also under a notification or a dialog it opened.
fn plugin_menu_mut(state: &mut AppState) -> Option<&mut PluginMenuState> {
    state
        .dialogs
        .iter_mut()
        .find_map(<PluginMenuState as DialogKind>::peek_mut)
}

/// `true` while the open Plugin Manager shows a spinner (the registry
/// index is loading or a Developer Tools operation runs).
fn plugin_menu_loading(state: &AppState) -> bool {
    state.dialogs.iter().any(|popup| {
        matches!(
            popup,
            PopupType::PluginMenu(menu)
                if menu.index_load == crate::app::state::popup::IndexLoad::Loading
                    || menu.dev_loading
        )
    })
}

/// A user menu command waiting to run (it opens a terminal screen; the
/// panels are read again when it ends).
pub fn process_pending_custom_command(state: &mut AppState, context: &AppContext) {
    if let Some(cmd) = state.pending_custom_command.take() {
        crate::app::actions::exec::run_in_active_panel(state, &cmd, context);
        state.mark_ui_dirty();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::{ActivePanel, ConnectionPromptState};
    use std::path::PathBuf;

    fn state() -> AppState {
        AppState::new(PathBuf::from("."), PathBuf::from("."))
    }

    #[test]
    fn a_failed_connection_keeps_its_dialog_open_under_the_error() {
        let mut state = state();
        state
            .dialogs
            .replace(PopupType::ConnectionPrompt(ConnectionPromptState::new(
                ActivePanel::Left,
                &[],
            )));
        state.dialogs.push(PopupType::info("connecting"));
        report_connect_failure(&mut state, &anyhow::anyhow!("no such host"));
        assert_eq!(state.dialogs.depth(), 2);
        assert!(matches!(state.dialogs.top(), Some(PopupType::Error(_))));
        state.dialogs.pop();
        assert!(matches!(
            state.dialogs.top(),
            Some(PopupType::ConnectionPrompt(_))
        ));
    }

    #[test]
    fn a_failed_restore_without_a_dialog_shows_only_the_error() {
        let mut state = state();
        report_connect_failure(&mut state, &anyhow::anyhow!("no such host"));
        assert_eq!(state.dialogs.depth(), 1);
        assert!(matches!(state.dialogs.top(), Some(PopupType::Error(_))));
    }
}

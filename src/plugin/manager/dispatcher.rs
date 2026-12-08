//! Dispatches `PluginRequest` values received from the plugin context
//! channel. Each variant mutates `AppState` (or, for the read-only
//! `GetStateSnapshot`, produces a snapshot value and sends it back via a
//! oneshot).
//!
//! The actual side-effect logic for the dispatchable variants lives in
//! `dispatch_actions.rs`; this file is the routing layer: one small handler
//! per request group.

use super::dispatch_actions::{dispatch_emit_action, set_focus};
use super::request::{NotifyPayload, PluginRequest};
use super::snapshot_build::build_snapshot;
use crate::app::context::AppContext;
use crate::app::state::popup::SelectDevPlugin;
use crate::app::state::{AppState, PendingPluginReply, PopupType};
use std::path::PathBuf;

use super::dispatch_actions::compute_file_cache_path;

/// Processes plugin requests in the main application loop.
pub fn process_plugin_requests(state: &mut AppState, context: &AppContext) {
    super::dialogs::settle_orphaned_plugin_dialogs(state);
    let active = state.get_active_panel();
    crate::plugin::workspace::set_active(
        matches!(active.source, crate::fs::vfs::PanelSource::Local)
            .then_some(active.current_path.as_path()),
    );

    if let Some(rx_mutex) = super::lifecycle::PLUGIN_REQ_RX.get()
        && let Ok(mut rx) = rx_mutex.try_lock()
    {
        while let Ok(req) = rx.try_recv() {
            apply_request(state, context, req);
        }
    }
}

/// Applies one request, marking the UI dirty when it may change what is on
/// screen: requests arrive between key presses, and the frame is only
/// painted when dirty (the Plugin Manager stayed on "Loading registry
/// index…" and notifications stayed hidden until a key was pressed).
pub fn apply_request(state: &mut AppState, context: &AppContext, req: PluginRequest) {
    let repaint = changes_the_screen(&req);
    dispatch_request(state, context, req);
    if repaint {
        state.mark_ui_dirty();
    }
}

/// `false` only for the requests that read state and answer the plugin.
fn changes_the_screen(req: &PluginRequest) -> bool {
    !matches!(
        req,
        PluginRequest::GetStateSnapshot(_)
            | PluginRequest::FileCache { .. }
            | PluginRequest::RemoteConnection { .. }
    )
}

/// Routes one request to its handler.
fn dispatch_request(state: &mut AppState, context: &AppContext, req: PluginRequest) {
    match req {
        PluginRequest::GetStateSnapshot(reply_tx) => {
            let _ = reply_tx.send(build_snapshot(state));
        }
        PluginRequest::ClipboardWritten { plugin, lines } => {
            state.dialogs.notify(PopupType::info(
                crate::config::localization::t("plugin_clipboard_multiline")
                    .replacen("{}", &plugin, 1)
                    .replacen("{}", &lines.to_string(), 1),
            ));
        }
        PluginRequest::RemoteConnection {
            scheme,
            domain,
            reply,
        } => {
            let _ = reply.send(super::snapshot_build::open_connection(
                state, &scheme, &domain,
            ));
        }
        PluginRequest::Notify { title, msg, level } => {
            super::dispatch_actions::render_notify(
                state,
                &NotifyPayload {
                    title,
                    content: msg,
                    level: Some(level),
                    timeout_secs: None,
                },
            );
        }
        PluginRequest::NotifyStructured(payload) => {
            super::dispatch_actions::render_notify(state, &payload);
        }
        PluginRequest::SetFocus { side } => set_focus(state, &side),
        PluginRequest::EmitAction {
            origin,
            name,
            args,
            reply_tx,
        } => {
            dispatch_emit_action(state, context, &origin, &name, &args);
            // Emit is fire-and-forget for the caller; send `null` so the
            // awaiting binding returns at once.
            if let Some(tx) = reply_tx {
                let _ = tx.send(serde_json::Value::Null);
            }
        }
        PluginRequest::FileCache {
            plugin,
            file_path,
            skip,
            reply_tx,
        } => {
            let _ = reply_tx.send(compute_file_cache_path(&plugin, &file_path, skip));
        }
        PluginRequest::SpawnCopyTask { from, to } => spawn_copy_task(state, context, from, to),
        other => dispatch_dialog_request(state, other),
    }
}

/// Requests that open plugin dialogs.
fn dispatch_dialog_request(state: &mut AppState, req: PluginRequest) {
    match req {
        PluginRequest::Confirm {
            title,
            msg,
            reply_tx,
        } => {
            log::warn!(
                "Plugin called deprecated `pairee.app.confirm(title, msg)`; \
                     migrate to `pairee.confirm({{ pos = ..., title = ..., body = ... }}) \
                     for a real dialog."
            );
            super::dialogs::open_confirm(state, title, msg, None, reply_tx);
        }
        PluginRequest::Input {
            title,
            default,
            reply_tx,
        } => {
            log::warn!(
                "Plugin called deprecated `pairee.app.input(title, default)`; \
                     migrate to `pairee.input({{ pos = ..., title = ..., value = ..., \
                     obscure = ..., realtime = ..., debounce = ... }}) for a real dialog."
            );
            super::dialogs::open_input(
                state,
                title,
                default,
                false,
                None,
                PendingPluginReply::LegacyInput(reply_tx),
            );
        }
        PluginRequest::InputDialog {
            title,
            default,
            position,
            obscure,
            realtime,
            debounce_secs,
            reply_tx,
        } => {
            log::info!(
                "Plugin input dialog: title={:?} obscure={} realtime={} debounce={}s",
                title,
                obscure,
                realtime,
                debounce_secs
            );
            // Realtime streaming needs an mpsc Recv (later). The dialog still
            // honours obscure + default + submit/cancel.
            super::dialogs::open_input(
                state,
                title,
                default,
                obscure,
                position,
                PendingPluginReply::Input(reply_tx),
            );
        }
        PluginRequest::ConfirmDialog {
            title,
            msg,
            position,
            reply_tx,
        } => super::dialogs::open_confirm(state, title, msg, position, reply_tx),
        PluginRequest::WhichPrompt {
            candidates,
            silent,
            reply_tx,
        } => super::dialogs::open_which(state, candidates, silent, reply_tx),
        other => dispatch_popup_update(state, other),
    }
}

/// Requests that refresh data shown by an open popup.
fn dispatch_popup_update(state: &mut AppState, req: PluginRequest) {
    match req {
        PluginRequest::UpdatePluginWidget { path, preview } => {
            // The Quick View may be under a notification: it still gets
            // the widget, and shows it when the notification is closed.
            let quick_view = state.dialogs.iter_mut().find_map(|popup| match popup {
                PopupType::QuickViewPanel(qv) if qv.path == path => Some(qv),
                _ => None,
            });
            if let Some(qv) = quick_view {
                qv.plugin = Some(*preview);
            }
        }
        PluginRequest::TrustReset { names } => state.plugins.trust_resets.extend(names),
        PluginRequest::InstalledChanged => state.plugins.installed_changed = true,
        PluginRequest::PluginFailed { plugin, message } => {
            state.dialogs.notify(PopupType::error(
                crate::config::localization::t("plugin_failed")
                    .replacen("{}", &plugin, 1)
                    .replacen("{}", &message, 1),
            ));
        }
        PluginRequest::RegistryIndexLoaded { index } => {
            // The manager may be under a dialog it opened (settings, a
            // confirmation): it still gets the index.
            let menu = state.dialogs.iter_mut().find_map(|popup| match popup {
                PopupType::PluginMenu(menu) => Some(menu),
                _ => None,
            });
            match (menu, index) {
                (Some(menu), Ok(index)) => menu.show_index(index),
                (Some(menu), Err(error)) => menu.show_index_error(error),
                (None, _) => {}
            }
        }
        PluginRequest::DevPluginScan { options } => open_dev_plugin_select(state, options),
        // The remaining variants are routed by the two dispatchers above.
        _ => {}
    }
}

/// Queues a copy job built from the transfer settings and minimizes the transfer bar.
fn spawn_copy_task(state: &mut AppState, context: &AppContext, from: PathBuf, to: PathBuf) {
    use crate::fs::transfer::job::{TransferJob, TransferOperation};
    use crate::fs::transfer::options_from_settings::transfer_options_from_settings;

    log::info!("Plugin requesting copy from {:?} to {:?}", from, to);
    let options = transfer_options_from_settings(&context.config.settings);
    let job = TransferJob::new(TransferOperation::Copy, vec![from], to, options);

    crate::app::transfer_submit::ensure_transfer_ui(state);
    if let Some(ref mut ts) = state.transfer {
        ts.engine.submit_job(job);
        ts.view_mode = crate::app::state::TransferViewMode::Minimized;
    }
}

/// Opens the `SelectDevPlugin` picker of a dev-plugin scan over the
/// current dialog (the Plugin Manager).
fn open_dev_plugin_select(state: &mut AppState, options: Vec<(String, String)>) {
    state.dialogs.push(SelectDevPlugin {
        options,
        cursor_idx: 0,
    });
}

use crate::app::context::AppContext;
use crate::app::state::popup::InfoMessage;
use crate::app::state::popup::UpdateAvailable;
use crate::app::state::{AppState, PopupType};
use crate::config::localization::t;
use crate::update::{UpdateInfo, UpdateProgress, UpdateStatus};

use tokio::sync::oneshot::error::TryRecvError;

/// Applies whatever the update check and a running self-update reported,
/// marking the UI dirty when anything changed: these arrive between key
/// presses, and the frame is only painted when dirty.
pub fn process_update_events(state: &mut AppState, context: &mut AppContext) {
    // Non-short-circuit `|`: every channel is drained on every pass.
    let changed = poll_update_check(state, context)
        | poll_download_progress(state)
        | poll_install_result(state);
    if changed {
        state.mark_ui_dirty();
    }
}

/// `true` while the "checking for updates" notice is on top.
fn checking_notice_on_top(state: &AppState) -> bool {
    matches!(state.dialogs.top(), Some(PopupType::Info(InfoMessage(msg))) if msg == &t("update_checking"))
}

/// `true` when the check finished.
fn poll_update_check(state: &mut AppState, context: &AppContext) -> bool {
    let check = state
        .update
        .check_rx
        .as_mut()
        .map(|rx| rx.try_recv())
        .unwrap_or(Err(TryRecvError::Empty));
    let notice = match check {
        Err(TryRecvError::Empty) => return false,
        Ok(Ok(Some(info))) => {
            state.update.check_rx = None;
            state.update.status = UpdateStatus::Idle;
            if checking_notice_on_top(state) {
                state.dialogs.clear();
            }
            show_update_found(state, context, info);
            return true;
        }
        Ok(Ok(None)) => t("update_no_updates"),
        Ok(Err(reason)) => t("update_check_failed").replace("{}", &reason),
        Err(TryRecvError::Closed) => {
            t("update_check_failed").replace("{}", &t("update_task_stopped"))
        }
    };
    state.update.check_rx = None;
    state.update.status = UpdateStatus::Idle;
    if checking_notice_on_top(state) {
        state.dialogs.replace(PopupType::info(notice));
    }
    true
}

/// Offers the update unless the user dismissed that version.
fn show_update_found(state: &mut AppState, context: &AppContext, info: UpdateInfo) {
    let dismissed = context
        .config
        .settings
        .dismissed_update_version
        .as_deref()
        .is_some_and(|d| d == info.tag);
    if !dismissed {
        state.update.available = Some(info.clone());
        if state.dialogs.is_empty() {
            state
                .dialogs
                .replace(PopupType::UpdateAvailable(UpdateAvailable {
                    info,
                    cursor_idx: 0,
                    install_progress: None,
                    error: None,
                    scroll_y: 0,
                }));
        }
    } else if state.dialogs.is_empty() {
        state.dialogs.replace(PopupType::info(
            t("update_available_ignored").replace("{}", &info.tag),
        ));
    }
}

/// `true` when the self-update moved on (a new download chunk or phase).
fn poll_download_progress(state: &mut AppState) -> bool {
    let Some(rx) = state.update.progress_rx.as_mut() else {
        return false;
    };
    match rx.has_changed() {
        Ok(true) => {}
        Ok(false) => return false,
        // The installer finished; its result follows on `install_rx`.
        Err(_) => {
            state.update.progress_rx = None;
            return false;
        }
    }
    let progress = *rx.borrow_and_update();
    state.update.progress = Some(progress);
    state.update.status = match progress {
        UpdateProgress::Downloading { .. } => UpdateStatus::Downloading(progress.ratio() as f32),
        UpdateProgress::Verifying | UpdateProgress::Installing => UpdateStatus::Installing,
    };
    if let Some(dialog) = state.dialogs.top_mut_as::<UpdateAvailable>() {
        dialog.install_progress = Some(progress);
    }
    true
}

/// `true` when the self-update finished, one way or the other.
fn poll_install_result(state: &mut AppState) -> bool {
    let install = state
        .update
        .install_rx
        .as_mut()
        .map(|rx| rx.try_recv())
        .unwrap_or(Err(TryRecvError::Empty));
    let result = match install {
        Err(TryRecvError::Empty) => return false,
        Ok(result) => result,
        Err(TryRecvError::Closed) => Err(t("update_installation_task_terminated")),
    };
    state.update.install_rx = None;
    state.update.progress_rx = None;
    state.update.progress = None;
    apply_install_result(state, result);
    true
}

fn apply_install_result(
    state: &mut AppState,
    result: Result<crate::update::installer::InstallResult, String>,
) {
    use crate::update::installer::InstallResult;
    match result {
        Ok(InstallResult::RestartRequired) => {
            state.update.status = UpdateStatus::Done;
            // Installed: nothing is left to offer until the next check.
            state.update.available = None;
            state
                .dialogs
                .replace(PopupType::info(t("update_installed_restart")));
        }
        Ok(InstallResult::ManagedCommandShown) => {
            state.update.status = UpdateStatus::Done;
        }
        #[cfg(target_os = "windows")]
        Ok(InstallResult::WindowsInstallerLaunched) => {
            state.update.status = UpdateStatus::Done;
            state.should_quit = true;
        }
        Err(err) => {
            state.update.status = UpdateStatus::Error(err.clone());
            if !show_install_error(state, err.clone()) {
                state
                    .dialogs
                    .replace(PopupType::info(t("update_failed").replace("{}", &err)));
            }
        }
    }
}

/// Puts `err` in the open update dialog; `false` when it is not on top.
fn show_install_error(state: &mut AppState, err: String) -> bool {
    let Some(UpdateAvailable {
        error,
        install_progress,
        ..
    }) = state.dialogs.top_mut_as::<UpdateAvailable>()
    else {
        return false;
    };
    *error = Some(err);
    *install_progress = None;
    true
}

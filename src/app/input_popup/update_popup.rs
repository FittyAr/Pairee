use crate::app::context::AppContext;
use crate::app::state::popup::UpdateAvailable;
use crate::app::state::popup::{Dialog, DialogScroll, KeyHandler};
use crate::app::state::{AppState, PopupType};
use crate::config::localization::t;
use crate::keybindings::Action;
use crate::ui::scrollbar::ScrollTargetId;
use crate::update::{UpdateProgress, UpdateStatus, detect::detect_install_method, installer};
use crossterm::event::{KeyCode, KeyEvent};
use tokio::sync::watch;

/// Handle keyboard input for the UpdateAvailable popup.
/// Returns Ok(None) if consumed, Ok(Some(action)) to bubble up, Err(()) to ignore.
pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let (info_clone, cursor_idx) = match state.dialogs.top() {
        Some(PopupType::UpdateAvailable(UpdateAvailable {
            info,
            cursor_idx,
            install_progress,
            ..
        })) => {
            // Block navigation while installing, but allow Esc or 'q' to
            // close the popup: the update goes on, and reopening it (the
            // update badge or "Check for updates") shows where it is.
            if install_progress.is_some() {
                if key.code == KeyCode::Esc || key.code == KeyCode::Char('q') {
                    state.dialogs.clear();
                }
                return Ok(None);
            }
            (info.clone(), *cursor_idx)
        }
        _ => return Err(()),
    };

    match key.code {
        KeyCode::Enter => activate_button(state, context, info_clone, cursor_idx),
        KeyCode::Esc | KeyCode::Char('q') => state.dialogs.clear(),
        code => move_in_popup(state, code),
    }
    Ok(None)
}

/// Scrolls the release notes (`Up`/`Down`/`PgUp`/`PgDn`, `j`/`k`) or moves
/// between the buttons (`Left`/`Right`/`Tab`, `h`/`l`).
fn move_in_popup(state: &mut AppState, code: KeyCode) {
    let Some(UpdateAvailable {
        scroll_y,
        cursor_idx,
        ..
    }) = state.dialogs.top_mut_as::<UpdateAvailable>()
    else {
        return;
    };
    match code {
        KeyCode::Up | KeyCode::Char('k' | 'K') => *scroll_y = scroll_y.saturating_sub(1),
        KeyCode::Down | KeyCode::Char('j' | 'J') => *scroll_y = scroll_y.saturating_add(1),
        KeyCode::PageUp => *scroll_y = scroll_y.saturating_sub(5),
        KeyCode::PageDown => *scroll_y = scroll_y.saturating_add(5),
        KeyCode::Left | KeyCode::BackTab | KeyCode::Char('h') => {
            *cursor_idx = cursor_idx.saturating_sub(1);
        }
        KeyCode::Right | KeyCode::Tab | KeyCode::Char('l') => {
            *cursor_idx = (*cursor_idx + 1).min(2);
        }
        _ => {}
    }
}

fn activate_button(
    state: &mut AppState,
    context: &mut AppContext,
    info: crate::update::UpdateInfo,
    cursor_idx: usize,
) {
    match cursor_idx {
        // 0 = "Update now" / "Copy command"
        0 => {
            let method = detect_install_method();
            if method.is_managed() {
                copy_managed_command(state, &method);
            } else {
                start_self_update(state, info, method);
            }
        }
        // 1 = "Remind me later" — close popup, will show again next session
        1 => state.dialogs.clear(),
        // 2 = "Ignore this version" — save dismissed tag to settings
        2 => {
            context.config.settings.dismissed_update_version = Some(info.tag.clone());
            context.config.save_logging();
            state.dialogs.clear();
            state.update.available = None;
        }
        _ => {}
    }
}

/// Package-manager installs: copies the upgrade command to the clipboard.
fn copy_managed_command(state: &mut AppState, method: &crate::update::detect::InstallMethod) {
    let Some(cmd) = method.managed_upgrade_command() else {
        return;
    };
    match crate::app::sys_helpers::clipboard::set_text(&cmd) {
        Ok(()) => {
            state.dialogs.clear();
            state
                .dialogs
                .replace(PopupType::info(t("update_cmd_copied").replace("{}", &cmd)));
        }
        Err(e) => {
            state
                .dialogs
                .replace(PopupType::error(t("clipboard_failed").replace("{}", &e)));
        }
    }
}

/// Downloads and installs the update in the background, reporting progress.
fn start_self_update(
    state: &mut AppState,
    info: crate::update::UpdateInfo,
    method: crate::update::detect::InstallMethod,
) {
    if state.update.installing() {
        return;
    }
    let first = UpdateProgress::Downloading {
        received: 0,
        total: 0,
    };
    let (progress_tx, progress_rx) = watch::channel(first);
    state.update.progress_rx = Some(progress_rx);
    state.update.progress = Some(first);
    state.update.status = UpdateStatus::Downloading(0.0);
    if let Some(dialog) = state.dialogs.top_mut_as::<UpdateAvailable>() {
        dialog.install_progress = Some(first);
        dialog.error = None;
    }

    let (install_tx, install_rx) = tokio::sync::oneshot::channel();
    state.update.install_rx = Some(install_rx);

    tokio::spawn(async move {
        let result = installer::perform_update(&info, &method, progress_tx).await;
        // `{:#}`: the cause too ("download failed: …: timed out").
        let _ = install_tx.send(result.map_err(|e| format!("{e:#}")));
        crate::app::jobs::wake_event_loop();
    });
}

impl Dialog for UpdateAvailable {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn closes_on_outside_click(&self) -> bool {
        true
    }
    fn resizable(&self) -> bool {
        true
    }
    fn scroll_mut(&mut self, id: ScrollTargetId) -> Option<DialogScroll<'_>> {
        (id == ScrollTargetId::UpdateNotes).then_some(DialogScroll::Offset(&mut self.scroll_y))
    }
}

//! Yes/No confirmations (quit, interrupt transfers, reload / discard editor
//! changes, clear history, retry as administrator, undo/redo, save setup,
//! uninstall a plugin).
//! One generic key handler; each question says what its answers do.

use crate::app::context::AppContext;
use crate::app::form::confirm_answer;
use crate::app::state::history::HistoryKind;
use crate::app::state::popup::{
    ConfirmClearHistory, ConfirmCloseLockedTab, ConfirmDiscardEditorChanges, ConfirmInterrupt,
    ConfirmQuit, ConfirmReload, ConfirmRetryAsAdmin, ConfirmUndo, ConfirmUninstallPlugin, Dialog,
    DialogKind, KeyHandler, KeyOutcome, SaveSetupConfirm,
};
use crate::app::state::{AdminOpKind, AppState, PopupType};
use crate::config::localization::t;
use crossterm::event::KeyEvent;
use std::path::PathBuf;

/// A Yes/No question: what Enter (or `y`) and Esc (or `n`) do. Every
/// dialog is closed before either runs.
pub trait Confirmation: DialogKind {
    /// `y` / `n` answer too (besides Enter / Esc).
    const LETTERS: bool = false;
    /// Asked over another dialog that stays open after the answer (only
    /// the question closes); otherwise every dialog closes.
    const NESTED: bool = false;

    fn confirm(self, state: &mut AppState, context: &mut AppContext);

    fn decline(self, _state: &mut AppState) {}
}

/// Keys of a confirmation of type `T`.
pub fn handle<T: Confirmation>(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> KeyOutcome {
    let Some(confirmed) = confirm_answer(&key, T::LETTERS) else {
        return Err(());
    };
    let Some(question) = state.dialogs.pop_as::<T>() else {
        return Err(());
    };
    if !T::NESTED {
        state.dialogs.clear();
    }
    if confirmed {
        question.confirm(state, context);
    } else {
        question.decline(state);
    }
    Ok(None)
}

macro_rules! confirmation_dialogs {
    ($($ty:ty),*) => {$(
        impl Dialog for $ty {
            fn key_handler(&self) -> KeyHandler {
                handle::<$ty>
            }
        }
    )*};
}
confirmation_dialogs!(
    ConfirmQuit,
    ConfirmUndo,
    ConfirmInterrupt,
    ConfirmReload,
    ConfirmDiscardEditorChanges,
    ConfirmClearHistory,
    ConfirmRetryAsAdmin,
    ConfirmUninstallPlugin,
    ConfirmCloseLockedTab,
    SaveSetupConfirm
);

impl Confirmation for ConfirmCloseLockedTab {
    const LETTERS: bool = true;

    fn confirm(self, state: &mut AppState, context: &mut AppContext) {
        state.close_tab(self.tab, context.config.settings.show_hidden);
    }
}

impl Confirmation for ConfirmQuit {
    fn confirm(self, state: &mut AppState, _context: &mut AppContext) {
        state.should_quit = true;
    }
}

impl Confirmation for ConfirmUndo {
    fn confirm(self, state: &mut AppState, context: &mut AppContext) {
        crate::app::actions::fs_ops::undo::confirm(state, context, self.direction);
    }
}

/// Asked from the transfer panel, which is shown again after the answer.
impl Confirmation for ConfirmInterrupt {
    fn confirm(self, state: &mut AppState, context: &mut AppContext) {
        cancel_transfers(state);
        state.refresh_both_panels(context.config.settings.show_hidden);
        reopen_transfer_panel(state);
    }

    fn decline(self, state: &mut AppState) {
        reopen_transfer_panel(state);
    }
}

fn reopen_transfer_panel(state: &mut AppState) {
    if let Some(ts) = state.transfer.as_mut() {
        ts.view_mode = crate::app::state::TransferViewMode::Expanded;
        state
            .dialogs
            .replace(crate::app::state::popup::TransferPanel);
    }
}

impl Confirmation for ConfirmReload {
    fn confirm(self, state: &mut AppState, _context: &mut AppContext) {
        crate::app::editor::open::reload_active_editor(state);
    }
}

impl Confirmation for ConfirmDiscardEditorChanges {
    const LETTERS: bool = true;

    fn confirm(self, state: &mut AppState, _context: &mut AppContext) {
        state.close_current_screen();
    }
}

impl Confirmation for ConfirmClearHistory {
    fn confirm(self, state: &mut AppState, context: &mut AppContext) {
        if let Some(kind) = HistoryKind::from_key(&self.history_type) {
            state.history.clear(kind);
        }
        state.history.save(&context.config.settings);
    }

    /// Back to the corresponding history list.
    fn decline(self, state: &mut AppState) {
        if let Some(kind) = HistoryKind::from_key(&self.history_type) {
            let list = kind.list_popup(&state.history, 0);
            state.dialogs.replace(list);
        }
    }
}

impl Confirmation for ConfirmRetryAsAdmin {
    fn confirm(self, state: &mut AppState, context: &mut AppContext) {
        elevate(state, context, self);
    }
}

/// What every modifying operation does when the system refused it for
/// lack of permission: with "Request administrator rights: For
/// modification" on, it is repeated as administrator at once; otherwise
/// the user is asked first.
pub(crate) fn offer_elevation(
    state: &mut AppState,
    context: &AppContext,
    retry: ConfirmRetryAsAdmin,
) {
    if context.config.settings.req_admin_modification {
        elevate(state, context, retry);
    } else {
        state.dialogs.replace(retry);
    }
}

/// Repeats `retry` as administrator: an error says why it failed, success
/// rereads the panels.
fn elevate(state: &mut AppState, context: &AppContext, retry: ConfirmRetryAsAdmin) {
    if tests_record(&retry) {
        return;
    }
    if let AdminOpKind::List { tab } = retry.op_kind {
        let folder = retry.paths.into_iter().next().unwrap_or_default();
        read_as_admin(state, context, tab, folder);
        return;
    }
    if let AdminOpKind::View = retry.op_kind {
        let file = retry.paths.into_iter().next().unwrap_or_default();
        view_as_admin(state, context, file);
        return;
    }
    if let Err(e) = retry_as_admin(state, retry.paths, retry.op_kind) {
        state.dialogs.replace(PopupType::error(e));
    } else {
        state.refresh_both_panels(context.config.settings.show_hidden);
    }
}

/// Asked over the Plugin Manager, whose Installed rows are refreshed.
impl Confirmation for ConfirmUninstallPlugin {
    const LETTERS: bool = true;
    const NESTED: bool = true;

    fn confirm(self, state: &mut AppState, context: &mut AppContext) {
        super::plugin_menu::installed::uninstall(state, context, &self.name);
    }
}

impl Confirmation for SaveSetupConfirm {
    fn confirm(self, state: &mut AppState, context: &mut AppContext) {
        // An explicit "Save setup" is the user's confirmation that an
        // invalid config.toml (already backed up) may be replaced.
        context.config.confirm_settings_overwrite();
        crate::app::sys_helpers::capture_setup(state, &mut context.config.settings);
        state.dialogs.clear();
        match context.config.save() {
            Ok(_) => state.toast(t("setup_saved_success")),
            Err(e) => state.dialogs.replace(PopupType::error(
                t("error_save_setup_failed").replace("{}", &e.to_string()),
            )),
        }
    }
}

/// Cancels the selected transfer job, or every active one.
fn cancel_transfers(state: &AppState) {
    let Some(ts) = &state.transfer else {
        return;
    };
    let jobs = ts.engine.queue.get_all();
    if let Some(job) = jobs.get(ts.queue_cursor) {
        super::transfer_panel::queue::cancel_job(ts, job);
    } else {
        jobs.iter()
            .filter(|j| j.is_active())
            .for_each(|j| j.cancel());
    }
}

#[cfg(test)]
thread_local! {
    /// The elevations asked for on this thread: tests record them instead
    /// of running the real `sudo` (or UAC).
    pub(crate) static ELEVATED: std::cell::RefCell<Vec<AdminOpKind>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Tests never elevate: `retry` is recorded in [`ELEVATED`].
#[cfg(test)]
fn tests_record(retry: &ConfirmRetryAsAdmin) -> bool {
    ELEVATED.with(|done| done.borrow_mut().push(retry.op_kind.clone()));
    true
}

#[cfg(not(test))]
fn tests_record(_retry: &ConfirmRetryAsAdmin) -> bool {
    false
}

/// Gets the sudo password (asked by sudo itself, outside the interface,
/// which is painted again afterwards), then shows `folder` in tab `tab`:
/// its listing runs as administrator with the credentials sudo keeps.
fn read_as_admin(
    state: &mut AppState,
    context: &AppContext,
    tab: crate::app::state::TabId,
    folder: PathBuf,
) {
    if !sudo_password(state, &folder, "folder_open_failed") {
        return;
    }
    if let Some((_, shown)) = state.panels.find_tab_mut(tab)
        && shown.panel.current_path != folder
    {
        shown.panel.open_path(folder);
    }
    state.refresh_tab(tab, context.config.settings.show_hidden, true);
}

/// Gets the sudo password (see [`read_as_admin`]), then reads `file`
/// again as administrator in its viewer.
fn view_as_admin(state: &mut AppState, context: &AppContext, file: PathBuf) {
    if sudo_password(state, &file, "viewer_read_error") {
        state.reopen_viewer_as_admin(file, &context.config.settings);
    }
}

/// Has sudo ask for the password to read `path` (outside the interface,
/// which is painted again afterwards) and keep it for the background job
/// that reads. On failure shows `error_key` ("… {path}: {reason}") and
/// returns `false`. Windows elevates through UAC, so nothing is asked
/// here.
fn sudo_password(state: &mut AppState, path: &std::path::Path, error_key: &str) -> bool {
    #[cfg(not(target_os = "windows"))]
    {
        use crate::fs::privileges::{authenticate, has_sudo_credentials};
        let message = t("admin_sudo_requesting_list").replacen("{}", &path.to_string_lossy(), 1);
        let refused = match authenticate(&message) {
            Ok(true) if has_sudo_credentials() => None,
            // sudo asks every time (`timestamp_timeout = 0`): a read in
            // the background could never use the password.
            Ok(true) => Some(t("admin_sudo_not_kept")),
            Ok(false) => Some(t("admin_sudo_failed")),
            Err(e) => Some(e.to_string()),
        };
        if let Some(reason) = refused {
            state.dialogs.replace(PopupType::error(
                t(error_key)
                    .replacen("{}", &path.to_string_lossy(), 1)
                    .replacen("{}", &reason, 1),
            ));
            return false;
        }
    }
    #[cfg(target_os = "windows")]
    let _ = (state, path, error_key);
    true
}

/// Repeats the failed mkdir / rename / delete / copy / move / mode change in the elevated helper (sudo
/// on Linux and macOS, UAC on Windows). Returns the error message.
fn retry_as_admin(
    state: &mut AppState,
    paths: Vec<PathBuf>,
    op_kind: AdminOpKind,
) -> Result<(), String> {
    use crate::fs::FsOperation;
    if cfg!(not(target_os = "windows")) {
        // sudo asks for the password on the terminal, outside the TUI.
        state.redraw.needs_clear = true;
    }
    let (ops, error_key) = match op_kind {
        AdminOpKind::MkDir => (
            paths
                .into_iter()
                .map(|path| FsOperation::MkDir { path })
                .collect(),
            "error_mkdir_failed",
        ),
        // The helper renames, as this process could not.
        AdminOpKind::Rename { src, target } => (
            vec![FsOperation::Move { src, dst: target }],
            "error_rename_error",
        ),
        AdminOpKind::Delete { .. } => (
            paths
                .into_iter()
                .map(|path| FsOperation::Delete { path })
                .collect(),
            "error_delete_as_admin_failed",
        ),
        // The folders first: the files go into them, and they get their
        // source's mode and times once the files are written.
        AdminOpKind::Transfer {
            moving,
            pairs,
            dirs,
            ..
        } => (
            dirs.into_iter()
                .map(|(src, dst)| FsOperation::CopyDir { src, dst })
                .chain(pairs.into_iter().map(|(src, dst)| match moving {
                    true => FsOperation::Move { src, dst },
                    false => FsOperation::Copy { src, dst },
                }))
                .collect(),
            "error_transfer_as_admin_failed",
        ),
        AdminOpKind::Attributes { mode } => (
            paths
                .into_iter()
                .map(|path| FsOperation::Chmod { path, mode })
                .collect(),
            "error_set_attrs_as_admin_failed",
        ),
        // Reading is not repeated: the panel or the viewer reads again.
        AdminOpKind::List { .. } | AdminOpKind::View => return Ok(()),
    };
    crate::fs::run_in_elevated_helper(ops).map_err(|e| format!("{} {e:#}", t(error_key)))
}

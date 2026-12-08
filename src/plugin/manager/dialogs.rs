//! Opens real TUI dialogs for plugin confirm / input / which requests.
//!
//! A plugin dialog goes over the dialogs already open (they come back when
//! it is answered); only an earlier plugin dialog, whose question is then
//! cancelled, gives way to it.
//!
//! Oneshot replies live in [`PluginHostState::pending_dialog`] because
//! [`PopupType`] is `Clone` and senders are not.

use super::request::{DialogPosition, WhichCandidate};
use crate::app::state::popup::PluginDialog;
use crate::app::state::{AppState, PendingPluginReply, PopupType};
use tokio::sync::oneshot;

pub fn is_plugin_dialog(popup: &PopupType) -> bool {
    matches!(popup, PopupType::Plugin(_))
}

/// If a reply is pending but the plugin dialog is gone, cancel the waiter.
/// A dialog under a notification is still open: it is answered once the
/// notification is closed.
pub fn settle_orphaned_plugin_dialogs(state: &mut AppState) {
    let orphaned =
        state.plugins.pending_dialog.is_some() && !state.dialogs.iter().any(is_plugin_dialog);
    if orphaned {
        state.plugins.cancel_pending();
    }
}

/// Shows `dialog` with its pending `reply`. The question of an earlier
/// plugin dialog is cancelled and that dialog closed; every other dialog
/// stays under the new one.
fn open(state: &mut AppState, reply: PendingPluginReply, dialog: PluginDialog) {
    state.plugins.cancel_pending();
    state.dialogs.remove_all::<PluginDialog>();
    state.plugins.pending_dialog = Some(reply);
    state.dialogs.push(dialog);
    state.mark_ui_dirty();
}

pub fn open_confirm(
    state: &mut AppState,
    title: String,
    msg: String,
    position: Option<DialogPosition>,
    reply_tx: oneshot::Sender<bool>,
) {
    let dialog = PluginDialog::Confirm {
        title,
        msg,
        cursor_idx: 0,
        position,
    };
    open(state, PendingPluginReply::Confirm(reply_tx), dialog);
}

pub fn open_input(
    state: &mut AppState,
    title: String,
    default: String,
    obscure: bool,
    position: Option<DialogPosition>,
    reply: PendingPluginReply,
) {
    let dialog = PluginDialog::Input {
        title,
        input: default.into(),
        obscure,
        position,
    };
    open(state, reply, dialog);
}

pub fn open_which(
    state: &mut AppState,
    candidates: Vec<WhichCandidate>,
    silent: bool,
    reply_tx: oneshot::Sender<Option<usize>>,
) {
    let dialog = PluginDialog::Which {
        candidates,
        silent,
        position: None,
    };
    open(state, PendingPluginReply::Which(reply_tx), dialog);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::manager::InputDialogResult;
    use std::path::PathBuf;

    fn test_state() -> AppState {
        AppState::new(PathBuf::from("."), PathBuf::from("."))
    }

    #[test]
    fn open_confirm_stores_pending_and_popup() {
        let mut state = test_state();
        let (tx, mut rx) = oneshot::channel();
        open_confirm(
            &mut state,
            "Overwrite?".into(),
            "file exists".into(),
            None,
            tx,
        );
        assert!(matches!(
            state.dialogs.top(),
            Some(PopupType::Plugin(crate::app::state::popup::PluginDialog::Confirm { title, .. })) if title == "Overwrite?"
        ));
        assert!(matches!(
            state.plugins.pending_dialog,
            Some(PendingPluginReply::Confirm(_))
        ));
        // Reply is not sent until the user answers.
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn opening_second_dialog_cancels_the_first() {
        let mut state = test_state();
        let (tx1, rx1) = oneshot::channel();
        open_confirm(&mut state, "one".into(), "a".into(), None, tx1);
        let (tx2, _rx2) = oneshot::channel();
        open_confirm(&mut state, "two".into(), "b".into(), None, tx2);
        assert!(!rx1.blocking_recv().unwrap());
        assert!(matches!(
            state.dialogs.top(),
            Some(PopupType::Plugin(crate::app::state::popup::PluginDialog::Confirm { title, .. })) if title == "two"
        ));
    }

    #[test]
    fn settle_cancels_when_popup_was_replaced() {
        let mut state = test_state();
        let (tx, rx) = oneshot::channel::<InputDialogResult>();
        open_input(
            &mut state,
            "Name".into(),
            "x".into(),
            false,
            None,
            PendingPluginReply::Input(tx),
        );
        state.dialogs.replace(PopupType::info("gone"));
        settle_orphaned_plugin_dialogs(&mut state);
        let result = rx.blocking_recv().unwrap();
        assert_eq!(result.event, 2);
        assert!(state.plugins.pending_dialog.is_none());
    }

    /// A plugin question goes over the open dialog (here F7 with a name
    /// typed); answering it gives that dialog back, text included. A
    /// notification over the question does not cancel it.
    #[test]
    fn a_plugin_dialog_goes_over_the_open_dialog_and_gives_it_back() {
        use crate::app::state::popup::{CreateKind, MkDirPrompt};
        let mut state = test_state();
        state.dialogs.replace(MkDirPrompt {
            input: "carpeta-a-medio".into(),
            cursor_idx: 0,
            process_multiple: false,
            kind: CreateKind::Folder,
        });
        let (tx, mut rx) = oneshot::channel::<InputDialogResult>();
        open_input(
            &mut state,
            "Name".into(),
            String::new(),
            false,
            None,
            PendingPluginReply::Input(tx),
        );
        assert_eq!(state.dialogs.depth(), 2);
        state.dialogs.notify(PopupType::info("from a plugin"));
        settle_orphaned_plugin_dialogs(&mut state);
        assert!(rx.try_recv().is_err(), "still waiting for the answer");

        // A second question replaces the first one only.
        let (tx2, _rx2) = oneshot::channel();
        open_confirm(&mut state, "Sure?".into(), "m".into(), None, tx2);
        assert_eq!(rx.blocking_recv().unwrap().event, 2, "first cancelled");
        let kinds: Vec<bool> = state.dialogs.iter().map(is_plugin_dialog).collect();
        assert_eq!(kinds, [false, false, true], "F7, notification, question");
        state.dialogs.pop();
        state.dialogs.pop();
        let prompt = state.dialogs.top_as::<MkDirPrompt>().expect("F7 is back");
        assert_eq!(prompt.input.text(), "carpeta-a-medio");
    }

    #[test]
    fn settle_keeps_pending_while_dialog_is_open() {
        let mut state = test_state();
        let (tx, mut rx) = oneshot::channel();
        open_confirm(&mut state, "t".into(), "m".into(), None, tx);
        settle_orphaned_plugin_dialogs(&mut state);
        assert!(state.plugins.pending_dialog.is_some());
        assert!(rx.try_recv().is_err());
    }
}

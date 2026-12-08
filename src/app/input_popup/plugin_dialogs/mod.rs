use crate::app::context::AppContext;
use crate::app::form::{FieldKey, field_key};
use crate::app::state::popup::PluginDialog;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::app::state::{AppState, PendingPluginReply, PopupType};
use crate::app::text_input::TextField;
use crate::keybindings::Action;
use crate::plugin::keyspec::key_matches_spec;
use crate::plugin::manager::InputDialogResult;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    _context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    match state.dialogs.top() {
        Some(PopupType::Plugin(PluginDialog::Confirm { .. })) => handle_confirm(state, key),
        Some(PopupType::Plugin(PluginDialog::Input { .. })) => handle_input(state, key),
        Some(PopupType::Plugin(PluginDialog::Which { .. })) => handle_which(state, key),
        _ => Err(()),
    }
}

fn handle_confirm(state: &mut AppState, key: KeyEvent) -> Result<Option<Action>, ()> {
    let Some(&PopupType::Plugin(PluginDialog::Confirm { cursor_idx, .. })) = state.dialogs.top()
    else {
        return Err(());
    };
    match key.code {
        KeyCode::Left | KeyCode::BackTab => {
            set_confirm_cursor(state, 0);
            Ok(None)
        }
        KeyCode::Right | KeyCode::Tab => {
            set_confirm_cursor(state, 1);
            Ok(None)
        }
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Char('s') | KeyCode::Char('S') => {
            finish_confirm(state, true);
            Ok(None)
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            finish_confirm(state, false);
            Ok(None)
        }
        KeyCode::Enter => {
            finish_confirm(state, cursor_idx == 0);
            Ok(None)
        }
        _ => Ok(None),
    }
}

fn set_confirm_cursor(state: &mut AppState, cursor_idx: usize) {
    if let Some(PopupType::Plugin(PluginDialog::Confirm {
        cursor_idx: idx, ..
    })) = state.dialogs.top_mut()
    {
        *idx = cursor_idx;
        state.mark_ui_dirty();
    }
}

fn finish_confirm(state: &mut AppState, accepted: bool) {
    if let Some(PendingPluginReply::Confirm(tx)) = state.plugins.pending_dialog.take() {
        let _ = tx.send(accepted);
    } else {
        state.plugins.cancel_pending();
    }
    close_answered(state);
}

fn handle_input(state: &mut AppState, key: KeyEvent) -> Result<Option<Action>, ()> {
    let Some(PopupType::Plugin(PluginDialog::Input { input, .. })) = state.dialogs.top_mut() else {
        return Err(());
    };
    match field_key(input, &key) {
        FieldKey::Submit => {
            let value = input.text().to_string();
            finish_input(state, value, 1);
        }
        FieldKey::Cancel => finish_input(state, String::new(), 2),
        FieldKey::Handled => state.mark_ui_dirty(),
        FieldKey::Other => {}
    }
    Ok(None)
}

fn finish_input(state: &mut AppState, value: String, event: i32) {
    match state.plugins.pending_dialog.take() {
        Some(PendingPluginReply::Input(tx)) => {
            let _ = tx.send(InputDialogResult { value, event });
        }
        Some(PendingPluginReply::LegacyInput(tx)) => {
            let _ = tx.send(value);
        }
        other => {
            state.plugins.pending_dialog = other;
            state.plugins.cancel_pending();
        }
    }
    close_answered(state);
}

fn handle_which(state: &mut AppState, key: KeyEvent) -> Result<Option<Action>, ()> {
    if matches!(key.code, KeyCode::Esc) {
        finish_which(state, None);
        return Ok(None);
    }

    let pressed = crate::keybindings::resolver::key_event_to_string(key);
    if pressed.is_empty() {
        return Ok(None);
    }

    let Some(PopupType::Plugin(PluginDialog::Which { candidates, .. })) = state.dialogs.top()
    else {
        return Err(());
    };
    let matched = candidates.iter().enumerate().find_map(|(i, cand)| {
        cand.on
            .iter()
            .any(|spec| key_matches_spec(&pressed, spec))
            .then_some(i + 1)
    });
    if let Some(idx) = matched {
        finish_which(state, Some(idx));
    }
    Ok(None)
}

fn finish_which(state: &mut AppState, index: Option<usize>) {
    if let Some(PendingPluginReply::Which(tx)) = state.plugins.pending_dialog.take() {
        let _ = tx.send(index);
    } else {
        state.plugins.cancel_pending();
    }
    close_answered(state);
}

/// Closes the answered plugin dialog (on top: it had the keys), giving
/// back the dialog it was opened over.
fn close_answered(state: &mut AppState) {
    state.dialogs.pop_as::<PluginDialog>();
    state.mark_ui_dirty();
}

#[cfg(test)]
mod tests;

impl Dialog for PluginDialog {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn focused_field_mut(&mut self) -> Option<&mut TextField> {
        match self {
            PluginDialog::Input { input, .. } => Some(input),
            _ => None,
        }
    }
    fn reads_raw_keys(&self) -> bool {
        true
    }
}

use crate::app::actions::fs_ops::extract::extract_to;
use crate::app::context::AppContext;
use crate::app::form::{FieldKey, field_key};
use crate::app::state::AppState;
use crate::app::state::popup::ExtractPrompt;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::app::text_input::TextField;
use crate::keybindings::Action;
use crossterm::event::KeyEvent;

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(ExtractPrompt { input, .. }) = state.dialogs.top_mut_as::<ExtractPrompt>() else {
        return Err(());
    };
    match field_key(input, &key) {
        FieldKey::Cancel => state.dialogs.clear(),
        FieldKey::Submit => {
            if let Some(prompt) = state.dialogs.pop_as::<ExtractPrompt>() {
                state.dialogs.clear();
                submit(state, context, prompt);
            }
        }
        FieldKey::Handled | FieldKey::Other => {}
    }
    Ok(None)
}

/// Queues one extraction per archive into the typed folder (taken from
/// the archives' folder when relative); nothing for an empty one.
fn submit(state: &mut AppState, context: &AppContext, prompt: ExtractPrompt) {
    let typed = prompt.input.text().trim();
    if typed.is_empty() {
        return;
    }
    let dest = prompt.base_dir.join(typed);
    for archive in &prompt.archives {
        extract_to(state, context, archive, dest.clone());
    }
}

impl Dialog for ExtractPrompt {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn focused_field_mut(&mut self) -> Option<&mut TextField> {
        Some(&mut self.input)
    }
}

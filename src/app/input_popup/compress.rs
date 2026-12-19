use crate::app::context::AppContext;
use crate::app::form::{FieldKey, field_key};
use crate::app::state::AppState;
use crate::app::state::popup::CompressPrompt;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::app::text_input::TextField;
use crate::keybindings::Action;
use crossterm::event::KeyEvent;

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    _context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(CompressPrompt { input, .. }) = state.dialogs.top_mut_as::<CompressPrompt>() else {
        return Err(());
    };
    match field_key(input, &key) {
        FieldKey::Cancel => state.dialogs.clear(),
        FieldKey::Submit => {
            if let Some(CompressPrompt {
                input,
                targets,
                dest_dir,
            }) = state.dialogs.pop_as::<CompressPrompt>()
            {
                submit(state, input.into_text(), targets, dest_dir);
            }
        }
        FieldKey::Handled | FieldKey::Other => {}
    }
    Ok(None)
}

/// Queues `<dest_dir>/<name>.zip` (nothing for an empty name).
fn submit(
    state: &mut AppState,
    mut name: String,
    targets: Vec<std::path::PathBuf>,
    dest_dir: std::path::PathBuf,
) {
    state.dialogs.clear();
    if name.is_empty() {
        return;
    }
    if !name.ends_with(".zip") {
        name.push_str(".zip");
    }
    // Like copy and move: the tagged items are done with.
    state.get_active_panel_mut().clear_selection();
    crate::app::transfer_submit::submit_simple(
        state,
        crate::fs::transfer::job::TransferOperation::Compress,
        targets,
        dest_dir.join(name),
        crate::fs::transfer::options::TransferOptions::default(),
        None,
        None,
    );
}

impl Dialog for CompressPrompt {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn focused_field_mut(&mut self) -> Option<&mut TextField> {
        Some(&mut self.input)
    }
}

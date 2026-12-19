//! Keys of the Compress dialog: the archive name, the format and level
//! (← / → or Space change them), the password (zip and 7z), OK, Cancel.

use crate::app::context::AppContext;
use crate::app::form::FormKey;
use crate::app::state::AppState;
use crate::app::state::popup::forms::COMPRESS_FORM;
use crate::app::state::popup::{CompressPrompt, Dialog, KeyHandler};
use crate::app::text_input::TextField;
use crate::fs::archive::create::{ArchivePassword, CompressFormat, CompressOptions};
use crate::keybindings::Action;
use crossterm::event::{KeyCode, KeyEvent};

pub const ROW_NAME: usize = 0;
pub const ROW_FORMAT: usize = 1;
pub const ROW_LEVEL: usize = 2;
pub const ROW_PASSWORD: usize = 3;
const BUTTON_CANCEL: usize = 5;

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    _context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(prompt) = state.dialogs.top_mut_as::<CompressPrompt>() else {
        return Err(());
    };
    let arrow = matches!(key.code, KeyCode::Left | KeyCode::Right);
    let forward = key.code != KeyCode::Left;
    match prompt.cursor_idx {
        ROW_FORMAT if arrow => {
            prompt.format = prompt.format.step(forward);
            return Ok(None);
        }
        ROW_LEVEL if arrow => {
            prompt.level = prompt.level.step(forward);
            return Ok(None);
        }
        _ => {}
    }
    let CompressPrompt {
        input,
        password,
        cursor_idx,
        format,
        ..
    } = prompt;
    let field = field_at(*cursor_idx, *format, input, password);
    match COMPRESS_FORM.handle(cursor_idx, field, &key) {
        FormKey::Toggle(ROW_FORMAT) => prompt.format = prompt.format.step(true),
        FormKey::Toggle(ROW_LEVEL) => prompt.level = prompt.level.step(true),
        FormKey::Activate(BUTTON_CANCEL) | FormKey::Cancel => state.dialogs.clear(),
        FormKey::Activate(_) => {
            if let Some(prompt) = state.dialogs.pop_as::<CompressPrompt>() {
                submit(state, prompt);
            }
        }
        FormKey::Toggle(_) | FormKey::Handled | FormKey::Other => {}
    }
    Ok(None)
}

/// The text field of the focused row: the name, or the password of a
/// format that takes one.
fn field_at<'a>(
    row: usize,
    format: CompressFormat,
    name: &'a mut TextField,
    password: &'a mut TextField,
) -> Option<&'a mut TextField> {
    match row {
        ROW_NAME => Some(name),
        ROW_PASSWORD if format.takes_password() => Some(password),
        _ => None,
    }
}

/// The archive's file name and format: a name that already ends in the
/// extension of a format is packed in that format.
fn name_and_format(name: &str, chosen: CompressFormat) -> (String, CompressFormat) {
    let lower = name.to_lowercase();
    let named = CompressFormat::ALL
        .into_iter()
        .find(|f| lower.ends_with(f.extension()) && lower.len() > f.extension().len());
    match named {
        Some(format) => (name.to_string(), format),
        None => (format!("{name}{}", chosen.extension()), chosen),
    }
}

/// Queues the archive (nothing for an empty name).
fn submit(state: &mut AppState, prompt: CompressPrompt) {
    state.dialogs.clear();
    let name = prompt.input.text().trim();
    if name.is_empty() {
        return;
    }
    let (name, format) = name_and_format(name, prompt.format);
    let options = CompressOptions {
        format,
        level: prompt.level,
        password: ArchivePassword::new(prompt.password.text()).filter(|_| format.takes_password()),
    };
    // Like copy and move: the tagged items are done with.
    state.get_active_panel_mut().clear_selection();
    crate::app::transfer_submit::submit_compress(
        state,
        prompt.targets,
        prompt.dest_dir.join(name),
        options,
    );
}

impl Dialog for CompressPrompt {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn focused_field_mut(&mut self) -> Option<&mut TextField> {
        let Self {
            input,
            password,
            cursor_idx,
            format,
            ..
        } = self;
        field_at(*cursor_idx, *format, input, password)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_extension_picks_the_format() {
        let zip = CompressFormat::Zip;
        assert_eq!(name_and_format("docs", zip), ("docs.zip".into(), zip));
        assert_eq!(
            name_and_format("docs.TAR.ZST", zip),
            ("docs.TAR.ZST".into(), CompressFormat::TarZst)
        );
        assert_eq!(
            name_and_format("docs", CompressFormat::SevenZ),
            ("docs.7z".into(), CompressFormat::SevenZ)
        );
        assert_eq!(name_and_format(".zip", zip), (".zip.zip".into(), zip));
    }
}

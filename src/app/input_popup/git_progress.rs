//! The progress popup of a Git network operation.

use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::app::state::popup::{Dialog, GitProgress, KeyHandler, KeyOutcome};
use crossterm::event::{KeyCode, KeyEvent};

/// Esc cancels the running operation, or closes the popup when nothing
/// runs any more.
fn handle(state: &mut AppState, key: KeyEvent, _context: &mut AppContext) -> KeyOutcome {
    if key.code == KeyCode::Esc {
        if state.git_op.is_running() {
            state.cancel_git_op();
        } else {
            state.dialogs.pop_as::<GitProgress>();
        }
    }
    Ok(None)
}

impl Dialog for GitProgress {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    /// A progress popup left without an operation (it ended while another
    /// dialog was over it) closes with Esc instead of swallowing every key.
    #[test]
    fn esc_closes_a_progress_popup_when_nothing_runs() {
        let mut state = AppState::new(".".into(), ".".into());
        let mut context = AppContext::new(AppConfig::default());
        state
            .dialogs
            .replace(crate::app::state::PopupType::info("x"));
        state.dialogs.push(GitProgress { title: "t".into() });
        handle(&mut state, KeyEvent::from(KeyCode::Esc), &mut context).unwrap();
        assert!(state.dialogs.top_as::<GitProgress>().is_none());
        assert_eq!(state.dialogs.depth(), 1);
    }
}

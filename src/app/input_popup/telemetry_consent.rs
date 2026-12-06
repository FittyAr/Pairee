//! Keyboard handler for the one-time diagnostics question.

use crate::app::context::AppContext;
use crate::app::list_nav::{ListKey, ListKeys, list_key};
use crate::app::state::AppState;
use crate::app::state::popup::TelemetryConsent;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::config::settings::Settings;
use crate::keybindings::Action;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(TelemetryConsent { cursor_idx }) = state.dialogs.top_mut_as::<TelemetryConsent>()
    else {
        return Err(());
    };
    let code = match key.code {
        KeyCode::Tab => KeyCode::Down,
        KeyCode::BackTab => KeyCode::Up,
        other => other,
    };
    let choices = TelemetryConsent::CHOICES;
    let (crash_reports, usage_stats) =
        match list_key(ListKeys::ARROWS, code, cursor_idx, choices.len()) {
            ListKey::Moved => {
                state.mark_ui_dirty();
                return Ok(None);
            }
            ListKey::Activate(idx) => choices[idx.min(choices.len() - 1)],
            // Esc: send nothing (and do not ask again).
            ListKey::Close => (false, false),
            ListKey::Other => return Ok(None),
        };
    apply_choice(&mut context.config.settings, crash_reports, usage_stats);
    // Saving also hands the choice to the telemetry worker.
    context.config.save_logging();
    state.dialogs.pop();
    state.mark_ui_dirty();
    Ok(None)
}

/// Records the answer. Does not persist; the caller saves.
pub fn apply_choice(settings: &mut Settings, crash_reports: bool, usage_stats: bool) {
    settings.telemetry_asked = true;
    settings.telemetry_crash_reports = crash_reports;
    settings.telemetry_usage_stats = usage_stats;
}

impl Dialog for TelemetryConsent {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::PopupType;
    use crossterm::event::{KeyEventKind, KeyEventState, KeyModifiers};

    fn make_key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    fn cursor(state: &AppState) -> usize {
        match state.dialogs.top() {
            Some(PopupType::TelemetryConsent(TelemetryConsent { cursor_idx })) => *cursor_idx,
            _ => panic!("expected the diagnostics question"),
        }
    }

    #[test]
    fn starts_on_send_nothing() {
        let (crash, usage) = TelemetryConsent::CHOICES[TelemetryConsent::new().cursor_idx];
        assert!(!crash && !usage);
    }

    #[test]
    fn arrows_move_between_choices() {
        let mut h = crate::test_harness::Harness::new();
        h.state.dialogs.replace(TelemetryConsent::new());
        let mut context = crate::app::AppContext::new(crate::config::AppConfig::default());
        handle(&mut h.state, make_key(KeyCode::Up), &mut context).unwrap();
        assert_eq!(cursor(&h.state), 1);
        handle(&mut h.state, make_key(KeyCode::Down), &mut context).unwrap();
        assert_eq!(cursor(&h.state), 2);
    }

    #[test]
    fn choices_set_the_switches() {
        let mut s = Settings::default();
        apply_choice(&mut s, true, false);
        assert!(s.telemetry_asked && s.telemetry_crash_reports && !s.telemetry_usage_stats);
        apply_choice(&mut s, false, false);
        assert!(s.telemetry_asked && !s.telemetry_crash_reports && !s.telemetry_usage_stats);
    }

    #[test]
    fn defaults_send_nothing() {
        let s = Settings::default();
        assert!(!s.telemetry_asked && !s.telemetry_crash_reports && !s.telemetry_usage_stats);
    }
}

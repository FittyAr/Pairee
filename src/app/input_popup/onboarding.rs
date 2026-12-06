//! Keyboard handler for the first-run keymap picker.

use crate::app::context::AppContext;
use crate::app::list_nav::{ListKey, ListKeys, list_key};
use crate::app::state::AppState;
use crate::app::state::popup::OnboardingKeymap;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::keybindings::Action;
use crate::ui::popup::onboarding::preset_ids;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(OnboardingKeymap { cursor_idx }) = state.dialogs.top_mut_as::<OnboardingKeymap>()
    else {
        return Err(());
    };
    // Tab / Shift+Tab move like Down / Up.
    let code = match key.code {
        KeyCode::Tab => KeyCode::Down,
        KeyCode::BackTab => KeyCode::Up,
        other => other,
    };
    let ids = preset_ids();
    let choice = match list_key(ListKeys::ARROWS, code, cursor_idx, ids.len()) {
        ListKey::Moved => {
            state.mark_ui_dirty();
            return Ok(None);
        }
        ListKey::Activate(idx) => Some(ids[idx.min(ids.len() - 1)]),
        ListKey::Close => None,
        ListKey::Other => return Ok(None),
    };
    apply_choice(context, state, choice);
    context.config.save_logging();
    Ok(None)
}

/// Apply the chosen preset (or keep the current one) and mark onboarding done.
/// Does not persist; the caller saves.
pub fn apply_choice(context: &mut AppContext, state: &mut AppState, preset: Option<&str>) {
    if let Some(name) = preset {
        context.config.keybindings.preset = name.to_string();
        context.resolver = crate::keybindings::KeybindingResolver::new(&context.config);
    }
    context.config.settings.onboarding_completed = true;
    state.dialogs.clear();
    if crate::telemetry::needs_consent(&context.config.settings) {
        state
            .dialogs
            .replace(crate::app::state::popup::TelemetryConsent::new());
    }
    state.mark_ui_dirty();
}

impl Dialog for OnboardingKeymap {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::PopupType;
    use crate::config::AppConfig;
    use crossterm::event::{KeyEventKind, KeyEventState, KeyModifiers};
    use std::path::PathBuf;

    fn ctx() -> AppContext {
        AppContext::new(AppConfig::default())
    }

    fn make_key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    #[test]
    fn down_wraps_through_presets() {
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        let mut context = ctx();
        state.dialogs.replace(OnboardingKeymap { cursor_idx: 0 });
        handle(&mut state, make_key(KeyCode::Down), &mut context).unwrap();
        match state.dialogs.top() {
            Some(PopupType::OnboardingKeymap(OnboardingKeymap { cursor_idx })) => {
                assert_eq!(*cursor_idx, 1)
            }
            _ => panic!("expected onboarding"),
        }
        for _ in 1..preset_ids().len() {
            handle(&mut state, make_key(KeyCode::Down), &mut context).unwrap();
        }
        match state.dialogs.top() {
            Some(PopupType::OnboardingKeymap(OnboardingKeymap { cursor_idx })) => {
                assert_eq!(*cursor_idx, 0)
            }
            _ => panic!("expected onboarding"),
        }
    }

    #[test]
    fn apply_choice_sets_neovim_and_completes() {
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        let mut context = ctx();
        state.dialogs.replace(OnboardingKeymap { cursor_idx: 1 });
        apply_choice(&mut context, &mut state, Some("neovim"));
        assert!(context.config.settings.onboarding_completed);
        assert_eq!(context.config.keybindings.preset, "neovim");
        assert!(state.dialogs.is_empty());
    }

    #[test]
    fn apply_choice_none_keeps_norton() {
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        let mut context = ctx();
        apply_choice(&mut context, &mut state, None);
        assert!(context.config.settings.onboarding_completed);
        assert_eq!(context.config.keybindings.preset, "norton");
    }
}

use crate::app::actions::handle_action;
use crate::app::context::AppContext;
use crate::app::input::handle_cli_input;
use crate::app::input_popup::handle_popup_input;
use crate::app::screen_input::handle_screen_input;
use crate::app::state::AppState;
use crate::terminal::{Event, TerminalBackend};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, ModifierKeyCode};

pub async fn handle_input_event(
    state: &mut AppState,
    context: &mut AppContext,
    terminal_backend: &mut TerminalBackend,
    event: Event,
) -> anyhow::Result<()> {
    match event {
        Event::Key(key) => {
            state.key_bar.held = held_after(state.key_bar.held, &key);

            // Filter out KeyRelease events on Windows to prevent double-step triggers
            if key.kind == KeyEventKind::Release {
                return Ok(());
            }
            // A real key ends mouse gestures (a drag, a menu shown by
            // pointing); Shift alone must not, it turns a drop into a move.
            if !matches!(key.code, KeyCode::Modifier(_)) {
                state.mouse.keyboard_used();
            }

            // Popups consume inputs first.
            if dispatch_popup_key(state, context, terminal_backend, key).await? {
                return Ok(());
            }

            // Screens consume inputs before CLI and Panels (unless it's a global shortcut)
            if handle_screen_input(state, key, context).is_ok() {
                return Ok(());
            }

            // CLI input takes priority next if applicable
            if handle_cli_input(state, key, context).is_ok() {
                return Ok(());
            }

            // Standard resolved actions
            let key_str = crate::keybindings::resolver::key_event_to_string(key);
            if !key_str.is_empty() {
                let payload = serde_json::json!({ "key": key_str });
                tokio::spawn(async move {
                    crate::plugin::hooks::emit_event("on_key", payload).await;
                });
            }

            if matches!(key.code, KeyCode::Esc) && context.resolver.is_ongoing() {
                context.resolver.reset();
                state.mark_ui_dirty();
                return Ok(());
            }

            if let Some(action) = context.resolver.resolve(key) {
                state.mark_ui_dirty();
                handle_action(state, action, context, terminal_backend).await?;
            } else if context.resolver.is_ongoing() {
                state.mark_ui_dirty();
            }
        }
        Event::ModifiersChanged(modifiers) => {
            state.key_bar.held = modifiers;
        }
        Event::Resize(w, h) => {
            apply_terminal_resize(state, w, h);
        }
        Event::Paste(text) => {
            crate::app::input::handle_paste(state, &text);
        }
        Event::Terminate => {
            tracing::info!("Application termination requested by OS signal");
            state.should_quit = true;
        }
        Event::Tick => {
            let now = std::time::Instant::now();
            if context.resolver.expire_pending(now) {
                state.mark_ui_dirty();
            }
            if context.config.settings.interface_clock {
                tick_clock(state, crate::ui::clock::text());
            }
            if crate::app::input_popup::reread_live_list(state, now) {
                state.mark_ui_dirty();
            }
            // Dragged files held at a panel's edge keep scrolling it.
            let gesture_now = state.mouse.now();
            if crate::app::mouse::file_drag::autoscroll(state, gesture_now) {
                state.mark_ui_dirty();
            }
        }
        Event::Mouse(mouse) => {
            if context.config.settings.mouse != crate::config::settings::MouseMode::Off
                && crate::app::mouse::handle(state, context, terminal_backend, mouse).await?
            {
                state.mark_ui_dirty();
            }
        }
    }
    Ok(())
}

/// Gives `key` to the open popup, if any; list keys of the preset act as
/// arrows there. Returns `true` when a popup was open (it owns all input).
pub async fn dispatch_popup_key(
    state: &mut AppState,
    context: &mut AppContext,
    terminal_backend: &mut TerminalBackend,
    key: KeyEvent,
) -> anyhow::Result<bool> {
    let popup_active = state.dialogs.is_open();
    // F1 over a dialog opens the help for it (closing the help returns to
    // the dialog); the help itself and dialogs with no topic keep the key.
    if popup_active
        && context.resolver.global_action(key) == Some(crate::keybindings::Action::Help)
        && !matches!(
            state.dialogs.top(),
            Some(crate::app::state::PopupType::Help(_))
        )
        && crate::app::help_topic::for_state(state).is_some()
    {
        crate::app::actions::ui_settings::help::open_help(state).await;
        return Ok(true);
    }
    let key = if popup_active {
        match crate::app::input_popup::list_keys::translate(state, &mut context.resolver, key) {
            Some(key) => key,
            None => return Ok(true),
        }
    } else {
        key
    };
    match handle_popup_input(state, key, context) {
        Ok(Some(action)) => {
            handle_action(state, action, context, terminal_backend).await?;
            Ok(true)
        }
        Ok(None) => {
            // A dialog closed over the quick view: show it again.
            if !state.dialogs.is_open() {
                state.update_quick_view_images(context.config.settings.image_preview_enabled);
            }
            Ok(true)
        }
        Err(()) => Ok(popup_active
            && !state
                .dialogs
                .top()
                .is_some_and(|top| top.dialog().passes_other_keys())),
    }
}

/// The modifiers held after `key`, for the F-key bar's layer. Only a
/// modifier key pressed or released on its own (kitty keyboard protocol)
/// says what is held: other terminals report Shift / Alt with a chord but
/// never when the modifier goes up, which left the bar on that layer.
/// There the bar follows the polled modifiers ([`Event::ModifiersChanged`]).
fn held_after(held: KeyModifiers, key: &KeyEvent) -> KeyModifiers {
    let KeyCode::Modifier(code) = key.code else {
        return held;
    };
    let own = modifier_of(code);
    match key.kind {
        KeyEventKind::Release => key.modifiers - own,
        KeyEventKind::Press | KeyEventKind::Repeat => key.modifiers | own,
    }
}

/// The modifier flag a modifier key sets (none for the ISO level shifts).
fn modifier_of(code: ModifierKeyCode) -> KeyModifiers {
    use ModifierKeyCode as M;
    match code {
        M::LeftShift | M::RightShift => KeyModifiers::SHIFT,
        M::LeftControl | M::RightControl => KeyModifiers::CONTROL,
        M::LeftAlt | M::RightAlt => KeyModifiers::ALT,
        M::LeftSuper | M::RightSuper => KeyModifiers::SUPER,
        M::LeftHyper | M::RightHyper => KeyModifiers::HYPER,
        M::LeftMeta | M::RightMeta => KeyModifiers::META,
        M::IsoLevel3Shift | M::IsoLevel5Shift => KeyModifiers::NONE,
    }
}

/// Repaints when the clock shows another minute (`time`, as the clock
/// writes it).
fn tick_clock(state: &mut AppState, time: String) {
    if state.redraw.clock != time {
        state.redraw.clock = time;
        state.mark_ui_dirty();
    }
}

/// Resize is a screen-mode change: request a full-screen clear on the next paint.
fn apply_terminal_resize(state: &mut AppState, width: u16, height: u16) {
    log::debug!("Terminal resized to {}x{}", width, height);
    state.redraw.needs_clear = true;
    let size = crate::terminal::pty::PtySize {
        rows: height,
        cols: width,
    };
    for screen in state.screens.iter() {
        if let crate::app::state::Screen::Terminal(ts) = screen {
            ts.resize(size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn key(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> KeyEvent {
        KeyEvent::new_with_kind(code, modifiers, kind)
    }

    #[test]
    fn a_new_minute_repaints_the_clock() {
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        state.redraw.dirty = false;
        tick_clock(&mut state, " 10:00 ".into());
        assert!(state.redraw.dirty, "first time");
        state.redraw.dirty = false;
        tick_clock(&mut state, " 10:00 ".into());
        assert!(!state.redraw.dirty, "same minute: nothing to paint");
        tick_clock(&mut state, " 10:01 ".into());
        assert!(state.redraw.dirty, "next minute");
    }

    #[test]
    fn only_modifier_keys_change_the_key_bar_layer() {
        use KeyEventKind::{Press, Release};
        let none = KeyModifiers::NONE;
        let shift = KeyModifiers::SHIFT;
        let alt = KeyModifiers::ALT;
        // Legacy terminals: `A` comes with Shift and Alt+Backspace with Alt,
        // and nothing says when they go up: the layer does not move.
        let capital = key(KeyCode::Char('A'), shift, Press);
        assert_eq!(held_after(none, &capital), none);
        let alt_backspace = key(KeyCode::Backspace, alt, Press);
        assert_eq!(held_after(none, &alt_backspace), none);
        assert_eq!(held_after(alt, &alt_backspace), alt, "polled state kept");
        // Kitty protocol: the modifier key itself goes down and up (crossterm
        // reports the key's own flag on both).
        let left_shift = KeyCode::Modifier(ModifierKeyCode::LeftShift);
        assert_eq!(held_after(none, &key(left_shift, shift, Press)), shift);
        assert_eq!(held_after(shift, &key(left_shift, shift, Release)), none);
        let right_alt = KeyCode::Modifier(ModifierKeyCode::RightAlt);
        assert_eq!(
            held_after(shift, &key(right_alt, shift | alt, Press)),
            shift | alt
        );
        assert_eq!(
            held_after(shift | alt, &key(right_alt, shift | alt, Release)),
            shift
        );
    }

    #[test]
    fn resize_requests_full_screen_clear() {
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        state.redraw.dirty = false;
        state.redraw.needs_clear = false;
        apply_terminal_resize(&mut state, 80, 24);
        assert!(state.redraw.needs_clear);
        assert!(state.needs_redraw());
    }
}

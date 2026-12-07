//! Key events in the form the rest of Pairee reads them, whatever keyboard
//! protocol the terminal speaks.
//!
//! With the kitty keyboard protocol and "report all keys as escape codes"
//! the terminal no longer sends the text a key types, only the key and its
//! modifiers: `Shift+a` is the `a` key with Shift and Caps Lock is a flag.
//! [`KEYBOARD_FLAGS`] asks for the shifted character as well ("report
//! alternate keys", which crossterm turns into `Char('A')` / `Char('!')`),
//! and [`normalize`] covers what that leaves out, so every text box gets
//! the character the user typed.

use crossterm::event::{KeyCode, KeyEvent, KeyEventState, KeyModifiers, KeyboardEnhancementFlags};

/// Kitty keyboard protocol flags pushed when the terminal supports it:
/// press / repeat / release events, modifier keys and unambiguous chords
/// (all keys as escape codes) and, for typing, the shifted character of
/// each key in the active layout (alternate keys).
pub const KEYBOARD_FLAGS: KeyboardEnhancementFlags = KeyboardEnhancementFlags::REPORT_EVENT_TYPES
    .union(KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES)
    .union(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);

/// Modifiers that turn a character key into a shortcut.
const SHORTCUT_MODIFIERS: KeyModifiers = KeyModifiers::CONTROL
    .union(KeyModifiers::ALT)
    .union(KeyModifiers::SUPER)
    .union(KeyModifiers::HYPER)
    .union(KeyModifiers::META);

/// The key event with the character it types:
/// - a letter that still carries Shift (a terminal that left out the
///   shifted key) becomes the capital letter, like crossterm reports it
///   when the shifted key is there;
/// - Caps Lock, reported as a state instead of applied to the key, flips
///   the case of a letter typed without Ctrl / Alt.
///
/// Legacy terminals already send `A` for `Shift+a` and the capital letter
/// with Caps Lock, so their events go through unchanged.
pub fn normalize(mut key: KeyEvent) -> KeyEvent {
    let KeyCode::Char(c) = key.code else {
        return key;
    };
    let mut c = c;
    if key.modifiers.contains(KeyModifiers::SHIFT)
        && let Some(upper) = single(c.to_uppercase())
        && c.is_lowercase()
    {
        c = upper;
        key.modifiers.remove(KeyModifiers::SHIFT);
    }
    if key.state.contains(KeyEventState::CAPS_LOCK) && !key.modifiers.intersects(SHORTCUT_MODIFIERS)
    {
        let flipped = if c.is_lowercase() {
            single(c.to_uppercase())
        } else if c.is_uppercase() {
            single(c.to_lowercase())
        } else {
            None
        };
        c = flipped.unwrap_or(c);
    }
    key.code = KeyCode::Char(c);
    key
}

/// The only character of `chars`, if there is exactly one (`ß` uppercases
/// to `SS`: that is left alone).
fn single(mut chars: impl Iterator<Item = char>) -> Option<char> {
    let first = chars.next()?;
    chars.next().is_none().then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEventKind;

    fn kitty(c: char, modifiers: KeyModifiers, state: KeyEventState) -> KeyEvent {
        KeyEvent::new_with_kind_and_state(KeyCode::Char(c), modifiers, KeyEventKind::Press, state)
    }

    fn typed(key: KeyEvent) -> (KeyCode, KeyModifiers) {
        let key = normalize(key);
        (key.code, key.modifiers)
    }

    const NONE: KeyModifiers = KeyModifiers::NONE;
    const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
    const CAPS: KeyEventState = KeyEventState::CAPS_LOCK;
    const NO_STATE: KeyEventState = KeyEventState::NONE;

    #[test]
    fn typing_needs_the_shifted_key_from_the_terminal() {
        assert!(KEYBOARD_FLAGS.contains(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS));
        // Kept: release events and modifier keys feed the F-key bar.
        assert!(KEYBOARD_FLAGS.contains(KeyboardEnhancementFlags::REPORT_EVENT_TYPES));
        assert!(KEYBOARD_FLAGS.contains(KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES));
    }

    #[test]
    fn shifted_keys_reported_by_the_terminal_pass_through() {
        // `CSI 97:65;2u` (Shift+a) and `CSI 49:33;2u` (Shift+1): crossterm
        // already gives the shifted character without Shift.
        assert_eq!(
            typed(kitty('A', NONE, NO_STATE)),
            (KeyCode::Char('A'), NONE)
        );
        assert_eq!(
            typed(kitty('!', NONE, NO_STATE)),
            (KeyCode::Char('!'), NONE)
        );
        assert_eq!(
            typed(kitty('a', NONE, NO_STATE)),
            (KeyCode::Char('a'), NONE)
        );
    }

    #[test]
    fn a_letter_left_with_shift_is_capitalized() {
        // `CSI 104;2u`: a terminal without the alternate key.
        assert_eq!(
            typed(kitty('h', SHIFT, NO_STATE)),
            (KeyCode::Char('H'), NONE)
        );
        assert_eq!(
            typed(kitty('ñ', SHIFT, NO_STATE)),
            (KeyCode::Char('Ñ'), NONE)
        );
        let ctrl_shift = KeyModifiers::CONTROL | SHIFT;
        assert_eq!(
            typed(kitty('p', ctrl_shift, NO_STATE)),
            (KeyCode::Char('P'), KeyModifiers::CONTROL)
        );
        // Not a letter: nothing to guess (the layout decides).
        assert_eq!(
            typed(kitty('1', SHIFT, NO_STATE)),
            (KeyCode::Char('1'), SHIFT)
        );
        assert_eq!(
            typed(kitty(' ', SHIFT, NO_STATE)),
            (KeyCode::Char(' '), SHIFT)
        );
        // Legacy terminals: the capital letter already carries Shift.
        assert_eq!(
            typed(kitty('A', SHIFT, NO_STATE)),
            (KeyCode::Char('A'), SHIFT)
        );
    }

    #[test]
    fn caps_lock_flips_letters_typed_without_shortcut_modifiers() {
        assert_eq!(typed(kitty('a', NONE, CAPS)), (KeyCode::Char('A'), NONE));
        // Caps Lock + Shift+a (`CSI 97:65;66u`) types a small letter.
        assert_eq!(typed(kitty('A', NONE, CAPS)), (KeyCode::Char('a'), NONE));
        assert_eq!(typed(kitty('a', SHIFT, CAPS)), (KeyCode::Char('a'), NONE));
        assert_eq!(typed(kitty('1', NONE, CAPS)), (KeyCode::Char('1'), NONE));
        let ctrl = KeyModifiers::CONTROL;
        assert_eq!(typed(kitty('a', ctrl, CAPS)), (KeyCode::Char('a'), ctrl));
    }

    #[test]
    fn other_keys_are_untouched() {
        let enter = KeyEvent::new(KeyCode::Enter, SHIFT);
        assert_eq!(normalize(enter), enter);
        let ss = kitty('ß', SHIFT, NO_STATE);
        assert_eq!(normalize(ss).code, KeyCode::Char('ß'));
    }
}

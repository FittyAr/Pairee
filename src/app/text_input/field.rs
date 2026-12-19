//! [`TextField`]: the single-line, grapheme-aware text box used by every
//! prompt (mkdir, rename, copy/move, filters, Git and SSH dialogs...).
//!
//! Key handling lives here once: typing, Backspace/Delete, Left/Right,
//! Home/End, `Ctrl+V` paste, select all (`Ctrl+A`) and the line-editing
//! deletions of a shell (`Ctrl+U`, `Ctrl+K`, `Ctrl+W`, `Ctrl+Backspace`,
//! `Alt+D` / `Ctrl+Delete`). The UI side renders it with
//! `crate::ui::popup::kit::FieldView`.

use super::{backspace, delete, floor_boundary, insert_char, next_boundary, prev_boundary};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Result of feeding a key to a [`TextField`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldEdit {
    /// The text changed.
    Edited,
    /// Only the cursor moved.
    Moved,
    /// The key is not a text-editing key; the caller may handle it.
    Ignored,
}

impl FieldEdit {
    /// `true` unless the key was ignored.
    pub fn consumed(self) -> bool {
        self != Self::Ignored
    }
}

/// A single-line text input with a cursor kept on grapheme boundaries.
#[derive(Debug, Clone, Default)]
pub struct TextField {
    text: String,
    /// Byte offset, always on a grapheme boundary.
    cursor: usize,
    /// The selected part (byte offsets on grapheme boundaries): all of a
    /// pre-filled value or after `Ctrl+A`, the name without its extension
    /// in a rename. Typing or pasting replaces it, a deleting key removes
    /// it and any other key drops the selection before acting.
    selected: Option<(usize, usize)>,
    /// Display columns scrolled out on the left when last drawn (kept so
    /// the text only scrolls when the cursor leaves the view, like the
    /// panels' `scroll_top`). Only `ui::popup::kit::FieldView` sets it.
    view_start: std::cell::Cell<usize>,
}

/// Byte offset where the extension of file name `name` starts (its length
/// when it has none; a leading dot does not start one).
fn stem_end(name: &str) -> usize {
    match name.rfind('.') {
        Some(0) | None => name.len(),
        Some(dot) => dot,
    }
}

/// Two fields are equal when their text, cursor and selection are: how far
/// one was scrolled when drawn is not part of its value.
impl PartialEq for TextField {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text && self.cursor == other.cursor && self.selected == other.selected
    }
}

impl Eq for TextField {}

impl TextField {
    /// A field holding `text` with the cursor at the end.
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor = text.len();
        Self {
            text,
            cursor,
            selected: None,
            view_start: Default::default(),
        }
    }

    /// A field pre-filled with a proposed value (a destination, a name, the
    /// last search...), all of it selected: the first character typed
    /// replaces it, the arrows keep it.
    pub fn prefilled(text: impl Into<String>) -> Self {
        let mut field = Self::new(text);
        field.select_all();
        field
    }

    /// Selects the whole text (nothing when it is empty), the cursor at the
    /// end.
    pub fn select_all(&mut self) {
        self.cursor = self.text.len();
        self.selected = (!self.text.is_empty()).then_some((0, self.text.len()));
    }

    /// A field holding a file name with the name selected and the cursor
    /// before the extension: typing replaces `report` and keeps `.pdf`
    /// (all of it is selected when there is no extension, as in a dot
    /// file like `.bashrc`).
    pub fn prefilled_stem(text: impl Into<String>) -> Self {
        let mut field = Self::new(text);
        let end = stem_end(&field.text);
        field.cursor = end;
        field.selected = (end > 0).then_some((0, end));
        field
    }

    /// `true` while part of the text is selected.
    pub fn is_selected(&self) -> bool {
        self.selected.is_some()
    }

    /// The selected byte range, if any.
    pub fn selection(&self) -> Option<(usize, usize)> {
        self.selected
    }

    /// Removes the selected text, if any. Returns `true` when it did.
    fn delete_selection(&mut self) -> bool {
        let Some((start, end)) = self.selected.take() else {
            return false;
        };
        self.text.replace_range(start..end, "");
        self.cursor = start;
        true
    }

    /// Display columns scrolled out on the left when last drawn.
    pub fn view_start(&self) -> usize {
        self.view_start.get()
    }

    /// Records how far the field is scrolled as drawn.
    pub fn set_view_start(&self, columns: usize) {
        self.view_start.set(columns);
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Cursor byte offset into [`Self::text`].
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn into_text(self) -> String {
        self.text
    }

    /// Replaces the text and moves the cursor to the end.
    pub fn set_text(&mut self, text: impl Into<String>) {
        *self = Self::new(text);
    }

    pub fn clear(&mut self) {
        self.set_text(String::new());
    }

    /// `true` when the cursor is after the last grapheme.
    pub fn cursor_at_end(&self) -> bool {
        self.cursor >= self.text.len()
    }

    /// Types `c` at the cursor (in place of the selection, if any).
    pub fn insert_char(&mut self, c: char) {
        self.delete_selection();
        insert_char(&mut self.text, &mut self.cursor, c);
    }

    /// Inserts `s` at the cursor, in place of the selection if any (no
    /// newline filtering; see [`Self::paste`]).
    pub fn insert_str(&mut self, s: &str) {
        self.delete_selection();
        let at = floor_boundary(&self.text, self.cursor);
        self.text.insert_str(at, s);
        self.cursor = floor_boundary(&self.text, at + s.len());
    }

    /// Inserts the first non-empty line of a paste payload. Returns `true`
    /// when something was inserted.
    pub fn paste(&mut self, raw: &str) -> bool {
        let line = first_paste_line(raw);
        if line.is_empty() {
            return false;
        }
        self.insert_str(&line);
        true
    }

    pub fn backspace(&mut self) -> bool {
        self.delete_selection() || backspace(&mut self.text, &mut self.cursor)
    }

    pub fn delete(&mut self) -> bool {
        self.delete_selection() || delete(&mut self.text, &mut self.cursor)
    }

    pub fn move_left(&mut self) {
        self.selected = None;
        self.cursor = prev_boundary(&self.text, self.cursor);
    }

    pub fn move_right(&mut self) {
        self.selected = None;
        self.cursor = next_boundary(&self.text, self.cursor);
    }

    pub fn move_home(&mut self) {
        self.selected = None;
        self.cursor = 0;
    }

    pub fn move_end(&mut self) {
        self.selected = None;
        self.cursor = self.text.len();
    }

    /// Puts the cursor at byte offset `at` (moved back to a grapheme
    /// boundary, clamped to the text), dropping the selection.
    pub fn set_cursor(&mut self, at: usize) {
        self.selected = None;
        self.cursor = floor_boundary(&self.text, at);
    }

    /// Deletes from the start of the text to the cursor (`Ctrl+U`).
    /// Returns `true` when text changed.
    pub fn delete_to_start(&mut self) -> bool {
        self.delete_range(0, self.cursor)
    }

    /// Deletes from the cursor to the end of the text (`Ctrl+K`).
    pub fn delete_to_end(&mut self) -> bool {
        self.delete_range(self.cursor, self.text.len())
    }

    /// Deletes the word before the cursor and the separators after it
    /// (`Ctrl+Backspace`). Words end at spaces and path separators, so in
    /// a path this takes off the last folder or file name.
    pub fn delete_word_left(&mut self) -> bool {
        let mut start = self.cursor;
        let mut seen_word = false;
        let graphemes: Vec<(usize, bool)> = word_graphemes(&self.text[..self.cursor]).collect();
        for &(at, is_word) in graphemes.iter().rev() {
            if seen_word && !is_word {
                break;
            }
            seen_word |= is_word;
            start = at;
        }
        self.delete_range(start, self.cursor)
    }

    /// Deletes the word after the cursor and the separators before it
    /// (`Alt+D`, `Ctrl+Delete`); words end as in [`Self::delete_word_left`].
    pub fn delete_word_right(&mut self) -> bool {
        let tail = &self.text[self.cursor..];
        let mut end = tail.len();
        let mut seen_word = false;
        for (at, is_word) in word_graphemes(tail) {
            if seen_word && !is_word {
                end = at;
                break;
            }
            seen_word |= is_word;
        }
        self.delete_range(self.cursor, self.cursor + end)
    }

    /// Deletes `start..end` (byte offsets on grapheme boundaries), or the
    /// selection when there is one; the cursor goes to `start`.
    fn delete_range(&mut self, start: usize, end: usize) -> bool {
        if self.delete_selection() {
            return true;
        }
        if start >= end {
            return false;
        }
        self.text.replace_range(start..end, "");
        self.cursor = start;
        true
    }

    /// Deletes the word before the cursor (and the spaces after it), as
    /// `Ctrl+W` in a shell. Returns `true` when text changed.
    pub fn delete_word_back(&mut self) -> bool {
        if self.delete_selection() {
            return true;
        }
        let head = &self.text[..self.cursor];
        let trimmed = head.trim_end();
        let start = trimmed
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
            .map_or(0, |(i, c)| i + c.len_utf8());
        if start == self.cursor {
            return false;
        }
        self.text.replace_range(start..self.cursor, "");
        self.cursor = start;
        true
    }

    /// Applies a text-editing key: printable characters, Backspace, Delete,
    /// Left/Right, Home/End, `Ctrl+V` (paste from the system clipboard),
    /// `Ctrl+A` (select all) and the shell's line-editing keys: `Ctrl+U`
    /// (delete to the start), `Ctrl+K` (to the end), `Ctrl+W` (the previous
    /// space-separated word), `Ctrl+Backspace` (the previous word or path
    /// component) and `Alt+D` / `Ctrl+Delete` (the next one).
    pub fn handle_key(&mut self, key: &KeyEvent) -> FieldEdit {
        let ctrl = is_plain_ctrl(key.modifiers);
        match key.code {
            KeyCode::Char('v' | 'V') if ctrl => {
                let pasted = crate::app::sys_helpers::clipboard::get_text()
                    .map(|raw| self.paste(&raw))
                    .unwrap_or(false);
                if pasted {
                    FieldEdit::Edited
                } else {
                    FieldEdit::Moved
                }
            }
            KeyCode::Char('a' | 'A') if ctrl => {
                self.select_all();
                FieldEdit::Moved
            }
            KeyCode::Char('u' | 'U') if ctrl => edited_or_moved(self.delete_to_start()),
            KeyCode::Char('k' | 'K') if ctrl => edited_or_moved(self.delete_to_end()),
            KeyCode::Char('w' | 'W') if ctrl => edited_or_moved(self.delete_word_back()),
            // Other Ctrl+letter chords are shortcuts, not text.
            KeyCode::Char(_) if ctrl => FieldEdit::Ignored,
            KeyCode::Char('d' | 'D') if is_alt_d(key) => edited_or_moved(self.delete_word_right()),
            KeyCode::Char(c) => {
                self.insert_char(c);
                FieldEdit::Edited
            }
            KeyCode::Backspace if ctrl => edited_or_moved(self.delete_word_left()),
            KeyCode::Delete if ctrl => edited_or_moved(self.delete_word_right()),
            KeyCode::Backspace => edited_or_moved(self.backspace()),
            KeyCode::Delete => edited_or_moved(self.delete()),
            KeyCode::Left => self.moved(Self::move_left),
            KeyCode::Right => self.moved(Self::move_right),
            KeyCode::Home => self.moved(Self::move_home),
            KeyCode::End => self.moved(Self::move_end),
            _ => FieldEdit::Ignored,
        }
    }

    /// `true` for a character key that [`Self::handle_key`] does not type:
    /// a `Ctrl` chord (paste, select all, deletions, or a dialog shortcut)
    /// or `Alt+D`. Fields that accept only some characters let these through.
    pub fn is_command_key(key: &KeyEvent) -> bool {
        matches!(key.code, KeyCode::Char(_)) && (is_plain_ctrl(key.modifiers) || is_alt_d(key))
    }

    /// Like [`Self::handle_key`] but only for the keys that change the text
    /// (characters, Backspace, Delete and their `Ctrl` / `Alt` chords); used by fields whose
    /// dialog binds the arrows / Home / End to something else.
    pub fn handle_edit_key(&mut self, key: &KeyEvent) -> FieldEdit {
        match key.code {
            KeyCode::Char(_) | KeyCode::Backspace | KeyCode::Delete => self.handle_key(key),
            _ => FieldEdit::Ignored,
        }
    }

    fn moved(&mut self, step: fn(&mut Self)) -> FieldEdit {
        step(self);
        FieldEdit::Moved
    }
}

impl From<String> for TextField {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl From<&str> for TextField {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl PartialEq<str> for TextField {
    fn eq(&self, other: &str) -> bool {
        self.text == other
    }
}

impl PartialEq<&str> for TextField {
    fn eq(&self, other: &&str) -> bool {
        self.text == *other
    }
}

impl std::fmt::Display for TextField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// `Ctrl` without `Alt` (`Ctrl+Alt` is AltGr on Windows and types characters).
fn is_plain_ctrl(mods: KeyModifiers) -> bool {
    mods.contains(KeyModifiers::CONTROL) && !mods.contains(KeyModifiers::ALT)
}

/// The graphemes of `text` with their byte offset and whether they belong to
/// a word (anything but spaces and path separators).
fn word_graphemes(text: &str) -> impl Iterator<Item = (usize, bool)> + '_ {
    use unicode_segmentation::UnicodeSegmentation;
    text.grapheme_indices(true).map(|(at, g)| {
        let separator = g
            .chars()
            .next()
            .is_some_and(|c| c.is_whitespace() || c == '/' || c == '\\');
        (at, !separator)
    })
}

/// `Alt+D` (delete the next word), not `Ctrl+Alt+D` (AltGr on Windows).
fn is_alt_d(key: &KeyEvent) -> bool {
    key.modifiers == KeyModifiers::ALT && matches!(key.code, KeyCode::Char('d' | 'D'))
}

fn edited_or_moved(changed: bool) -> FieldEdit {
    if changed {
        FieldEdit::Edited
    } else {
        FieldEdit::Moved
    }
}

/// First non-empty line of a paste payload (`\r` stripped).
pub fn first_paste_line(raw: &str) -> String {
    raw.replace('\r', "")
        .lines()
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn type_into(field: &mut TextField, text: &str) {
        for c in text.chars() {
            field.handle_key(&key(KeyCode::Char(c)));
        }
    }

    #[test]
    fn typing_and_cursor_keys() {
        let mut field = TextField::default();
        type_into(&mut field, "ñandú");
        assert_eq!(field.text(), "ñandú");
        field.handle_key(&key(KeyCode::Home));
        field.handle_key(&key(KeyCode::Right));
        type_into(&mut field, "X");
        assert_eq!(field.text(), "ñXandú");
        field.handle_key(&key(KeyCode::End));
        assert_eq!(
            field.handle_key(&key(KeyCode::Backspace)),
            FieldEdit::Edited
        );
        assert_eq!(field.text(), "ñXand");
        field.handle_key(&key(KeyCode::Home));
        assert_eq!(field.handle_key(&key(KeyCode::Delete)), FieldEdit::Edited);
        assert_eq!(field.text(), "Xand");
        assert_eq!(field.handle_key(&key(KeyCode::Enter)), FieldEdit::Ignored);
    }

    #[test]
    fn altgr_characters_are_typed() {
        let mut field = TextField::default();
        let altgr = KeyModifiers::CONTROL | KeyModifiers::ALT;
        field.handle_key(&KeyEvent::new(KeyCode::Char('@'), altgr));
        assert_eq!(field.text(), "@");
        let ctrl_s = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL);
        assert_eq!(field.handle_key(&ctrl_s), FieldEdit::Ignored);
        assert_eq!(field.text(), "@");
    }

    #[test]
    fn paste_inserts_first_line_at_cursor() {
        let mut field = TextField::new("ab");
        field.move_left();
        assert!(field.paste("\r\nXY\r\nignored"));
        assert_eq!(field.text(), "aXYb");
        assert_eq!(field.cursor(), 3);
        assert!(!field.paste("\n\n"));
    }

    #[test]
    fn edit_keys_leave_arrows_to_the_caller() {
        let mut field = TextField::new("ab");
        assert_eq!(
            field.handle_edit_key(&key(KeyCode::Left)),
            FieldEdit::Ignored
        );
        assert!(field.cursor_at_end());
        assert!(field.handle_edit_key(&key(KeyCode::Backspace)).consumed());
        assert_eq!(field.text(), "a");
    }

    fn chord(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    fn ctrl(c: char) -> KeyEvent {
        chord(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    #[test]
    fn a_prefilled_value_is_replaced_by_the_first_character() {
        let mut field = TextField::prefilled("/tmp/dest/conf.txt");
        assert!(field.is_selected());
        type_into(&mut field, "/b");
        assert_eq!(field.text(), "/b");
        assert!(!field.is_selected());
        assert_eq!(field.cursor(), 2);
        // Nothing to select in an empty field.
        assert!(!TextField::prefilled("").is_selected());
    }

    #[test]
    fn cursor_keys_drop_the_selection_and_move() {
        let mut field = TextField::prefilled("abc");
        assert_eq!(field.handle_key(&key(KeyCode::Left)), FieldEdit::Moved);
        assert!(!field.is_selected());
        assert_eq!(field.cursor(), 2);
        type_into(&mut field, "X");
        assert_eq!(field.text(), "abXc");
        for code in [KeyCode::Home, KeyCode::End, KeyCode::Right] {
            let mut field = TextField::prefilled("abc");
            field.handle_key(&key(code));
            assert!(!field.is_selected(), "{code:?}");
            type_into(&mut field, "X");
            assert_eq!(field.text().len(), 4, "{code:?} keeps the text");
        }
        let mut field = TextField::prefilled("abc");
        field.handle_key(&key(KeyCode::Home));
        assert_eq!(field.cursor(), 0);
    }

    #[test]
    fn deleting_keys_and_paste_take_the_whole_selection() {
        for k in [
            key(KeyCode::Backspace),
            key(KeyCode::Delete),
            ctrl('u'),
            ctrl('k'),
            ctrl('w'),
            chord(KeyCode::Backspace, KeyModifiers::CONTROL),
            chord(KeyCode::Char('d'), KeyModifiers::ALT),
        ] {
            let mut field = TextField::prefilled("a b/c");
            assert_eq!(field.handle_key(&k), FieldEdit::Edited, "{k:?}");
            assert!(field.is_empty(), "{k:?}");
        }
        let mut field = TextField::prefilled("old");
        assert!(field.paste("new"));
        assert_eq!(field.text(), "new");
        assert!(!field.paste(""), "an empty paste keeps the selection");
    }

    #[test]
    fn ctrl_a_selects_everything() {
        let mut field = TextField::new("abc");
        field.move_home();
        assert_eq!(field.handle_key(&ctrl('a')), FieldEdit::Moved);
        assert!(field.is_selected());
        assert!(field.cursor_at_end());
        type_into(&mut field, "z");
        assert_eq!(field.text(), "z");
    }

    #[test]
    fn line_editing_keys() {
        let mut field = TextField::new("one two");
        field.set_cursor(4);
        assert_eq!(field.handle_key(&ctrl('u')), FieldEdit::Edited);
        assert_eq!((field.text(), field.cursor()), ("two", 0));
        assert_eq!(field.handle_key(&ctrl('u')), FieldEdit::Moved);

        let mut field = TextField::new("one two");
        field.set_cursor(3);
        assert_eq!(field.handle_key(&ctrl('k')), FieldEdit::Edited);
        assert_eq!((field.text(), field.cursor()), ("one", 3));
        assert_eq!(field.handle_key(&ctrl('k')), FieldEdit::Moved);

        // Ctrl+W: back to the previous space, like a shell.
        let mut field = TextField::new("cp /a/b ");
        assert_eq!(field.handle_key(&ctrl('w')), FieldEdit::Edited);
        assert_eq!(field.text(), "cp ");
    }

    #[test]
    fn word_keys_stop_at_path_separators() {
        let ctrl_bs = chord(KeyCode::Backspace, KeyModifiers::CONTROL);
        let mut field = TextField::new("/tmp/dest/conf-copia.txt/");
        assert_eq!(field.handle_key(&ctrl_bs), FieldEdit::Edited);
        assert_eq!(field.text(), "/tmp/dest/");
        field.handle_key(&ctrl_bs);
        assert_eq!(field.text(), "/tmp/");
        field.handle_key(&ctrl_bs);
        field.handle_key(&ctrl_bs);
        assert_eq!(field.text(), "");
        assert_eq!(field.handle_key(&ctrl_bs), FieldEdit::Moved);

        for next_word in [
            chord(KeyCode::Char('d'), KeyModifiers::ALT),
            chord(KeyCode::Delete, KeyModifiers::CONTROL),
        ] {
            let mut field = TextField::new("C:\\Users\\ñandú\\x y");
            field.set_cursor("C:\\Users".len());
            assert_eq!(field.handle_key(&next_word), FieldEdit::Edited);
            assert_eq!(field.text(), "C:\\Users\\x y", "{next_word:?}");
            assert_eq!(field.cursor(), "C:\\Users".len());
        }
        let mut field = TextField::new("ab");
        assert_eq!(
            field.handle_key(&chord(KeyCode::Delete, KeyModifiers::CONTROL)),
            FieldEdit::Moved
        );
    }

    #[test]
    fn altgr_d_types_and_ctrl_chords_are_commands() {
        let mut field = TextField::default();
        let altgr = KeyModifiers::CONTROL | KeyModifiers::ALT;
        field.handle_key(&chord(KeyCode::Char('d'), altgr));
        assert_eq!(field.text(), "d");
        assert!(TextField::is_command_key(&ctrl('u')));
        assert!(TextField::is_command_key(&chord(
            KeyCode::Char('d'),
            KeyModifiers::ALT
        )));
        assert!(!TextField::is_command_key(&key(KeyCode::Char('u'))));
        assert!(!TextField::is_command_key(&chord(
            KeyCode::Char('d'),
            altgr
        )));
    }

    #[test]
    fn first_paste_line_strips_cr_and_extra_lines() {
        assert_eq!(first_paste_line("hello\r\nworld"), "hello");
        assert_eq!(first_paste_line("\n\nfoo"), "foo");
        assert_eq!(first_paste_line(""), "");
    }

    #[test]
    fn a_prefilled_name_selects_only_its_stem() {
        let mut field = TextField::prefilled_stem("report.final.pdf");
        assert_eq!(field.selection(), Some((0, 12)));
        field.insert_char('x');
        assert_eq!(field.text(), "x.pdf");
        assert_eq!(field.cursor(), 1);
        let mut dot = TextField::prefilled_stem(".bashrc");
        assert_eq!(dot.selection(), Some((0, 7)));
        dot.move_left();
        assert!(!dot.is_selected());
        let mut plain = TextField::prefilled_stem("Makefile");
        assert!(plain.backspace());
        assert_eq!(plain.text(), "");
    }
}

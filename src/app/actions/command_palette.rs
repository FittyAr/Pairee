//! Command palette (Ctrl+Shift+P): fuzzy list of logical actions.

use crate::app::state::AppState;
use crate::app::state::popup::CommandPalette;
use crate::config::localization::t;
use crate::keybindings::registry::{self, ActionDef, Bindable};
use crate::keybindings::{Action, plugin_commands};
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

/// Build the full catalogue of palette entries (label, action): built-in
/// actions and the commands of the loaded plugins.
pub fn all_palette_items() -> Vec<(String, Action)> {
    let mut items: Vec<(String, Action)> = registry::palette_defs()
        .map(|def: &ActionDef| (registry::label_for(def.action), def.action))
        .chain(plugin_commands::active().into_iter().map(|(id, cmd)| {
            (
                format!("{} · {}", cmd.plugin, cmd.title),
                Action::Plugin(id),
            )
        }))
        .collect();
    items.sort_by(|a, b| a.0.cmp(&b.0));
    items
}

/// How a word of the query is found in an entry, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    /// The start of a word: `del` in "Delete".
    WordStart,
    /// Elsewhere in one piece: `lder` in "Folder".
    Contiguous,
    /// Its letters in order, each one in the word of the previous letter
    /// or starting a later word: `cpth` in "Copy path".
    WordStarts,
    /// Only a loose fuzzy match, kept when its score is high (accents
    /// typed without them, for instance).
    Fuzzy,
}

/// Lowest fuzzy score per query letter a [`Fit::Fuzzy`] match needs. A
/// letter matched in a run scores about 28, one picked out of an
/// unrelated word about 8 ("trash" against "Right folder to command line"
/// scores 41 for 5 letters).
const MIN_FUZZY_PER_CHAR: u32 = 24;

/// Lower-case words of `text` (split at anything not a letter or digit).
fn words(text: &str) -> Vec<Vec<char>> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.chars().collect())
        .collect()
}

/// `query` matches letter by letter where each letter is in the word of
/// the previous one (after it) or starts a later word; the first letter
/// starts a word.
fn word_starts(query: &[char], words: &[Vec<char>]) -> bool {
    fn from(query: &[char], words: &[Vec<char>], word: usize, at: usize) -> bool {
        let Some((&first, rest)) = query.split_first() else {
            return true;
        };
        let in_word = words[word]
            .iter()
            .enumerate()
            .skip(at)
            .filter(|(_, c)| **c == first)
            .any(|(i, _)| from(rest, words, word, i + 1));
        in_word || starts_later(query, words, word + 1)
    }
    fn starts_later(query: &[char], words: &[Vec<char>], next: usize) -> bool {
        (next..words.len())
            .filter(|&w| words[w].first() == query.first())
            .any(|w| from(&query[1..], words, w, 1))
    }
    !query.is_empty() && starts_later(query, words, 0)
}

/// How `word` (lower case) fits `hay`, if it does at all.
fn fit(word: &str, hay: &str, hay_words: &[Vec<char>], matcher: &mut Matcher) -> Option<Fit> {
    let chars: Vec<char> = word.chars().collect();
    if hay_words.iter().any(|w| w.starts_with(&chars)) {
        return Some(Fit::WordStart);
    }
    if hay.to_lowercase().contains(word) {
        return Some(Fit::Contiguous);
    }
    if word_starts(&chars, hay_words) {
        return Some(Fit::WordStarts);
    }
    let pattern = Pattern::parse(word, CaseMatching::Ignore, Normalization::Smart);
    let mut buf = Vec::new();
    let score = pattern.score(Utf32Str::new(hay, &mut buf), matcher)?;
    (score >= MIN_FUZZY_PER_CHAR * chars.len() as u32).then_some(Fit::Fuzzy)
}

/// Other words the palette finds `action` by, in the active language
/// (`palette_keywords_<id>`, such as "configuration" for *Settings*);
/// empty when it has none.
fn keywords(action: Action) -> String {
    let key = format!("palette_keywords_{}", action.id());
    let words = t(&key);
    if words == key { String::new() } else { words }
}

/// Palette entries matching `query`: every word of it must be found in the
/// label or the keymap id. The exact id comes first, then entries whose
/// words match at word starts, then in one piece, then letter by letter at
/// word starts, then strong fuzzy matches; within each, the fuzzy score.
pub fn filter_items(query: &str) -> Vec<(String, Action)> {
    let items = all_palette_items();
    let q = query.trim();
    if q.is_empty() {
        return items;
    }
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(q, CaseMatching::Ignore, Normalization::Smart);
    let mut buf = Vec::new();
    let exact_id = q.to_lowercase().replace(' ', "_");
    let query_words: Vec<String> = q
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect();
    let mut scored: Vec<(bool, Fit, u32, String, Action)> = Vec::new();
    for (label, action) in items {
        // The keymap id and the action's keywords are searchable too, and
        // typing the id exactly wins.
        let hay = format!("{label} {} {}", action.id(), keywords(action));
        let hay_words = words(&hay);
        let worst = query_words
            .iter()
            .map(|w| fit(w, &hay, &hay_words, &mut matcher))
            .try_fold(Fit::WordStart, |worst, fit| fit.map(|f| worst.max(f)));
        let Some(worst) = worst else {
            continue;
        };
        let score = pattern
            .score(Utf32Str::new(&hay, &mut buf), &mut matcher)
            .unwrap_or(0);
        scored.push((action.id() == exact_id, worst, score, label, action));
    }
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.3.cmp(&b.3))
    });
    scored
        .into_iter()
        .map(|(_, _, _, label, action)| (label, action))
        .collect()
}

/// Open the palette popup on `state`.
pub fn open_palette(state: &mut AppState) {
    let items = all_palette_items();
    state.dialogs.replace(CommandPalette {
        query: Default::default(),
        cursor_idx: 0,
        items,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_includes_copy_path() {
        assert!(
            all_palette_items()
                .iter()
                .any(|(_, action)| *action == Action::CopyPath)
        );
    }

    #[test]
    fn filter_copy_path_matches_query() {
        let items = filter_items("copy path");
        assert!(items.iter().any(|(_, action)| *action == Action::CopyPath));
    }

    #[test]
    fn filter_fuzzy_abbreviation_finds_copy_path() {
        let items = filter_items("cpth");
        assert!(
            items.iter().any(|(_, action)| *action == Action::CopyPath),
            "nucleo should fuzzy-match 'cpth' to copy path, got {items:?}"
        );
    }

    #[test]
    fn filter_ranks_better_matches_first() {
        let items = filter_items("copy");
        let pos_copy = items.iter().position(|(_, a)| *a == Action::Copy);
        let pos_path = items.iter().position(|(_, a)| *a == Action::CopyPath);
        assert!(pos_copy.is_some() && pos_path.is_some());
        assert!(
            pos_copy.unwrap() <= pos_path.unwrap(),
            "exact 'copy' should rank at least as high as 'copy path', got {items:?}"
        );
    }

    /// QA: "trash" listed "Right/Left folder to command line", whose
    /// letters it only picks out one by one from unrelated words.
    #[test]
    fn scattered_letters_do_not_match() {
        let items = filter_items("trash");
        assert_eq!(items[0].1, Action::Trash, "{items:?}");
        assert!(
            !items.iter().any(|(_, a)| matches!(
                a,
                Action::InsertLeftPathToCli | Action::InsertRightPathToCli
            )),
            "{items:?}"
        );
    }

    #[test]
    fn word_starts_rank_before_matches_inside_words() {
        let items = filter_items("tab");
        let first_other = items.iter().position(|(label, _)| {
            !label
                .to_lowercase()
                .split(' ')
                .any(|w| w.starts_with("tab"))
        });
        let last_tab = items.iter().rposition(|(label, _)| {
            label
                .to_lowercase()
                .split(' ')
                .any(|w| w.starts_with("tab"))
        });
        if let (Some(other), Some(tab)) = (first_other, last_tab) {
            assert!(tab < other, "{items:?}");
        }
        assert!(!items.iter().any(|(_, a)| *a == Action::About), "{items:?}");
    }

    #[test]
    fn letters_at_word_starts_match_across_words() {
        let chars = |s: &str| s.chars().collect::<Vec<_>>();
        let hay = words("Copy path to clipboard copy_path");
        assert!(word_starts(&chars("cpth"), &hay));
        assert!(word_starts(&chars("ptc"), &hay));
        assert!(!word_starts(&chars("opy"), &hay), "must start a word");
        assert!(!word_starts(
            &chars("trash"),
            &words("Right folder to command line")
        ));
    }

    /// QA: "configuration" found nothing, the entry being *Settings*.
    #[test]
    fn keywords_find_an_action_by_other_words() {
        use crate::config::localization::translator::with_test_language;
        let finds = |query: &str| {
            filter_items(query)
                .iter()
                .any(|(_, a)| *a == Action::SystemSettings)
        };
        with_test_language("en", || {
            assert!(
                finds("configuration"),
                "{:?}",
                filter_items("configuration")
            );
            assert!(finds("settings"));
        });
        with_test_language("es", || {
            assert!(
                finds("configuración"),
                "{:?}",
                filter_items("configuración")
            );
            assert!(finds("ajustes"));
        });
    }

    #[test]
    fn filter_unknown_query_is_empty() {
        assert!(filter_items("zzzz-no-such-action").is_empty());
    }
}

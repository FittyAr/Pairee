//! Key → text lookup shared by Pairee's own strings ([`t`]) and plugin
//! translations (`pairee.t`): an active dictionary with a fallback one,
//! plus `{name}` interpolation.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use super::types::{CURRENT_TRANSLATIONS, TRANSLATIONS_SECTION};

/// Flat key → text dictionary.
pub type Dictionary = HashMap<String, String>;

static ENGLISH_TRANSLATIONS: OnceLock<Dictionary> = OnceLock::new();

fn english() -> &'static Dictionary {
    ENGLISH_TRANSLATIONS.get_or_init(|| embedded(include_str!("../../../lang/en.toml")))
}

/// The translations of a language file built into the binary.
pub(super) fn embedded(text: &str) -> Dictionary {
    parse_dictionary(text, Some(TRANSLATIONS_SECTION)).expect("embedded language file parses")
}

/// `text` (TOML) as a flat dictionary: the whole document, or only its
/// `section` table. `None` when it does not parse or lacks the section.
pub fn parse_dictionary(text: &str, section: Option<&str>) -> Option<Dictionary> {
    let table: toml::Table = toml::from_str(text).ok()?;
    match section {
        None => Some(flatten_table(&table)),
        Some(name) => table.get(name)?.as_table().map(flatten_table),
    }
}

/// [`parse_dictionary`] of the file at `path` (`None` when unreadable).
/// Pairee's language files keep their texts in `[translations]`; a
/// plugin's `lang/<code>.toml` is the dictionary itself.
pub fn read_dictionary(path: &Path, section: Option<&str>) -> Option<Dictionary> {
    parse_dictionary(&std::fs::read_to_string(path).ok()?, section)
}

/// Returns the centralized default English translation for a key.
#[cfg(test)]
pub fn get_default_english_translation(key: &str) -> String {
    english()
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

/// `key` in `active`, else in `fallback`.
pub fn lookup<'a>(active: &'a Dictionary, fallback: &'a Dictionary, key: &str) -> Option<&'a str> {
    active
        .get(key)
        .or_else(|| fallback.get(key))
        .map(String::as_str)
}

/// Replaces every `{name}` in `text` with its value.
pub fn interpolate<'a>(text: &str, vars: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    vars.into_iter()
        .fold(text.to_string(), |acc, (name, value)| {
            acc.replace(&format!("{{{name}}}"), value)
        })
}

/// Flattens nested TOML tables into dotted keys (`[menu] open = "x"` →
/// `menu.open`); non-string leaves are skipped.
pub fn flatten_table(table: &toml::Table) -> Dictionary {
    fn walk(prefix: &str, table: &toml::Table, out: &mut Dictionary) {
        for (key, value) in table {
            let full = if prefix.is_empty() {
                key.clone()
            } else {
                format!("{prefix}.{key}")
            };
            match value {
                toml::Value::String(s) => {
                    out.insert(full, s.clone());
                }
                toml::Value::Table(inner) => walk(&full, inner, out),
                _ => {}
            }
        }
    }
    let mut out = Dictionary::new();
    walk("", table, &mut out);
    out
}

/// Translates a key using the active language translation map.
/// Falls back to the centralized English translation if the key is not found.
pub fn t(key: &str) -> String {
    #[cfg(test)]
    if let Some(text) = THREAD_LANGUAGE.with_borrow(|language| {
        let language = language.as_ref()?;
        Some(lookup(language, english(), key).map_or_else(|| key.to_string(), str::to_owned))
    }) {
        return text;
    }
    let empty = Dictionary::new();
    let guard = CURRENT_TRANSLATIONS.get().and_then(|lock| lock.read().ok());
    let active = guard.as_deref().unwrap_or(&empty);
    lookup(active, english(), key).map_or_else(|| key.to_string(), str::to_owned)
}

#[cfg(test)]
thread_local! {
    /// The language [`t`] uses on this test thread instead of the global
    /// one (other tests may switch that at any time).
    static THREAD_LANGUAGE: std::cell::RefCell<Option<Dictionary>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `f` with [`t`] on this thread reading `lang/<code>.toml`.
#[cfg(test)]
pub fn with_test_language<R>(code: &str, f: impl FnOnce() -> R) -> R {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("lang/{code}.toml"));
    let language = read_dictionary(&path, Some(TRANSLATIONS_SECTION)).expect("language file");
    THREAD_LANGUAGE.set(Some(language));
    let result = f();
    THREAD_LANGUAGE.set(None);
    result
}

/// Fills each `{}` of `text`, in order, with the next of `args`; a `{}`
/// left without an argument stays as it is. Arguments are inserted
/// verbatim, so a `{}` inside one is never filled in turn.
pub fn fill(text: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    for arg in args {
        let Some(at) = rest.find("{}") else { break };
        out.push_str(&rest[..at]);
        out.push_str(arg);
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

/// [`t`] with its `{}` placeholders filled by `args` (see [`fill`]).
pub fn t_fill(key: &str, args: &[&str]) -> String {
    fill(&t(key), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_replaces_positional_placeholders_once_each() {
        assert_eq!(fill("{} of {}", &["a{}", "b"]), "a{} of b");
        assert_eq!(fill("{} and {}", &["x"]), "x and {}");
        assert_eq!(fill("none", &["x"]), "none");
    }

    #[test]
    fn lookup_prefers_active_then_fallback() {
        let active = Dictionary::from([("a".to_string(), "A!".to_string())]);
        let fallback = Dictionary::from([
            ("a".to_string(), "a".to_string()),
            ("b".to_string(), "b".to_string()),
        ]);
        assert_eq!(lookup(&active, &fallback, "a"), Some("A!"));
        assert_eq!(lookup(&active, &fallback, "b"), Some("b"));
        assert_eq!(lookup(&active, &fallback, "c"), None);
    }

    #[test]
    fn nested_tables_flatten_to_dotted_keys() {
        let table: toml::Table =
            toml::from_str("top = 'x'\n[menu]\nopen = 'Open'\nn = 3\n").unwrap();
        let flat = flatten_table(&table);
        assert_eq!(flat.get("top").map(String::as_str), Some("x"));
        assert_eq!(flat.get("menu.open").map(String::as_str), Some("Open"));
        assert!(!flat.contains_key("menu.n"));
    }

    #[test]
    fn dictionaries_come_from_a_section_or_the_whole_file() {
        let text = "language_name = 'X'
[translations]
a = 'A'
";
        let section = parse_dictionary(text, Some(TRANSLATIONS_SECTION)).unwrap();
        assert_eq!(section.get("a").map(String::as_str), Some("A"));
        assert_eq!(section.len(), 1);
        let whole = parse_dictionary(text, None).unwrap();
        assert_eq!(whole.get("translations.a").map(String::as_str), Some("A"));
        assert_eq!(parse_dictionary("a = 'A'", Some("translations")), None);
        assert_eq!(parse_dictionary("a = [", None), None);
    }

    #[test]
    fn interpolate_replaces_named_placeholders() {
        assert_eq!(
            interpolate("Hi {name}, {name}! {x}", [("name", "Ana")]),
            "Hi Ana, Ana! {x}"
        );
    }
}

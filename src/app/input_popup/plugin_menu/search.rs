use super::toast::{Toast, spawn_with_toast};
use crate::app::list_nav::{ListKey, ListKeys, list_key};
use crate::config::localization::t;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_search(
    key: KeyEvent,
    trust: crate::plugin::updater::RegistryTrust,
    cursor_idx: &mut usize,
    registry: &mut Vec<(String, String, String, String)>,
    all_registry: &[(String, String, String, String)],
    search_query: &mut String,
    editing_query: &mut bool,
) {
    // Navigation always works, also while typing the query.
    if list_key(ListKeys::FULL, key.code, cursor_idx, registry.len()) == ListKey::Moved {
        return;
    }
    match key.code {
        // ── Install selected plugin (only outside edit mode) ─────────────────
        KeyCode::Char('i') | KeyCode::Char('I') if !*editing_query => {
            if let Some((name, _, _, _)) = registry.get(*cursor_idx) {
                let name = name.clone();
                let ok = Toast {
                    title: t("plugin_toast_install_title"),
                    msg: t("plugin_toast_install_ok").replace("{}", &name),
                };
                let err = Toast {
                    title: t("plugin_toast_install_err_title"),
                    msg: t("plugin_toast_install_err").replace("{}", &name),
                };
                spawn_with_toast(
                    async move { crate::plugin::updater::install(&name, None, &trust).await },
                    ok,
                    err,
                );
            }
        }

        // ── Activate edit mode with '/' when not already editing ─────────────
        KeyCode::Char('/') if !*editing_query => {
            *editing_query = true;
        }

        // ── Text editing (only in edit mode) ─────────────────────────────────
        KeyCode::Backspace if *editing_query => {
            search_query.pop();
            apply_filter(registry, all_registry, search_query);
            *cursor_idx = 0;
        }
        KeyCode::Char(c) if *editing_query => {
            search_query.push(c);
            apply_filter(registry, all_registry, search_query);
            *cursor_idx = 0;
        }
        KeyCode::Enter if *editing_query => {
            *editing_query = false;
        }

        _ => {}
    }
}

/// Shows every entry of `all_registry` again, leaving the cursor on the
/// plugin it was on (the first row if nothing was selected).
pub fn show_all_keeping_selection(
    registry: &mut Vec<(String, String, String, String)>,
    all_registry: &[(String, String, String, String)],
    cursor_idx: &mut usize,
) {
    let selected = registry.get(*cursor_idx).map(|(name, ..)| name.clone());
    registry.clear();
    registry.extend_from_slice(all_registry);
    *cursor_idx = selected
        .and_then(|name| registry.iter().position(|(n, ..)| *n == name))
        .unwrap_or(0);
}

/// Filters `all_registry` into `registry` based on `query`.
/// If query is empty, all entries are shown.
pub fn apply_filter(
    registry: &mut Vec<(String, String, String, String)>,
    all_registry: &[(String, String, String, String)],
    query: &str,
) {
    let filter = crate::app::text_filter::TextFilter::new(query);
    *registry = all_registry
        .iter()
        .filter(|(name, _, desc, author)| {
            filter.matches_any([name, desc, author].map(String::as_str))
        })
        .cloned()
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str) -> (String, String, String, String) {
        (name.into(), "1.0.0".into(), String::new(), String::new())
    }

    #[test]
    fn showing_all_keeps_the_selected_plugin() {
        let all = vec![
            entry("archive-inspect"),
            entry("disk-usage"),
            entry("hash-check"),
        ];
        // Unfiltered: the cursor stays where it was.
        let mut registry = all.clone();
        let mut cursor = 1;
        show_all_keeping_selection(&mut registry, &all, &mut cursor);
        assert_eq!(registry, all);
        assert_eq!(cursor, 1);
        // Filtered down to one row: the cursor follows that plugin.
        apply_filter(&mut registry, &all, "hash");
        let mut cursor = 0;
        show_all_keeping_selection(&mut registry, &all, &mut cursor);
        assert_eq!(registry[cursor].0, "hash-check");
        // Nothing matched: back to the first row.
        apply_filter(&mut registry, &all, "zzz");
        let mut cursor = 0;
        show_all_keeping_selection(&mut registry, &all, &mut cursor);
        assert_eq!(cursor, 0);
    }
}

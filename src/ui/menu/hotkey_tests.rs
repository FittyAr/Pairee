//! Every item of a menu has its own hotkey letter, in each shipped language.

use super::{get_menu_items, get_menu_titles};
use crate::app::state::{ActivePanel, AppState};
use crate::config::AppConfig;
use crate::config::localization::t;
use crate::config::localization::translator::with_test_language;
use crate::keybindings::KeybindingResolver;
use crate::ui::hotkey::parse_hotkey;
use std::collections::HashMap;
use std::path::PathBuf;

/// Menus 0..=10 (top menus and their submenus).
const MENUS: std::ops::RangeInclusive<usize> = 0..=10;

/// `"<letter>: <label>, <label>"` for each letter two labels share.
fn shared_hotkeys(labels: &[String]) -> Vec<String> {
    let mut by_letter: HashMap<char, Vec<&str>> = HashMap::new();
    for label in labels {
        if let Some(letter) = parse_hotkey(label).hotkey {
            by_letter.entry(letter).or_default().push(label);
        }
    }
    let mut shared: Vec<String> = by_letter
        .into_iter()
        .filter(|(_, labels)| labels.len() > 1)
        .map(|(letter, labels)| format!("{letter}: {}", labels.join(", ")))
        .collect();
    shared.sort();
    shared
}

/// Every menu with every optional row shown, for both Git states.
fn all_menus() -> Vec<(usize, Vec<String>)> {
    let mut config = AppConfig::default();
    let settings = &mut config.settings;
    settings.ssh_enabled = true;
    settings.git_enabled = true;
    settings.plugins_enabled = true;
    settings.plugins_developer_mode = true;
    let resolver = KeybindingResolver::new(&config);
    let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
    let mut menus = Vec::new();
    for branch in [None, Some("main".to_string())] {
        state.panels.side_mut(ActivePanel::Left).git_branch = branch.clone();
        state.panels.side_mut(ActivePanel::Right).git_branch = branch;
        for menu in MENUS {
            let mut labels: Vec<String> = get_menu_items(menu, &state, &resolver, &config.settings)
                .into_iter()
                .filter(|item| !item.is_separator)
                .map(|item| item.label)
                .collect();
            // Shown on a remote panel only.
            if matches!(menu, 0 | 4) {
                labels.push(t("menu_disconnect_ssh"));
            }
            menus.push((menu, labels));
        }
    }
    menus
}

#[test]
fn menu_items_never_share_a_hotkey() {
    for code in ["en", "es"] {
        with_test_language(code, || {
            let titles = shared_hotkeys(&get_menu_titles());
            assert!(titles.is_empty(), "{code} menu bar: {titles:?}");
            for (menu, labels) in all_menus() {
                let shared = shared_hotkeys(&labels);
                assert!(shared.is_empty(), "{code} menu {menu}: {shared:?}");
            }
        });
    }
}

/// An entry goes without a letter only when none is left for it: every
/// letter of its label (that a keyboard types directly: ASCII or `ñ`) is
/// already the letter of another entry of the menu. The Files menu has
/// more entries than the alphabet has letters, so some must.
#[test]
fn an_entry_lacks_a_hotkey_only_when_its_letters_are_taken() {
    let typeable = |c: &char| c.is_ascii_alphabetic() || *c == 'ñ';
    let mut free = Vec::new();
    for code in ["en", "es"] {
        with_test_language(code, || {
            for (menu, labels) in all_menus() {
                let taken: Vec<char> = labels
                    .iter()
                    .filter_map(|label| parse_hotkey(label).hotkey)
                    .collect();
                for label in &labels {
                    let parsed = parse_hotkey(label);
                    if parsed.hotkey.is_some() {
                        continue;
                    }
                    let left: String = parsed
                        .clean_text
                        .to_lowercase()
                        .chars()
                        .filter(typeable)
                        .filter(|c| !taken.contains(c))
                        .collect();
                    if !left.is_empty() {
                        free.push(format!("{code} menu {menu}: {label} could use {left:?}"));
                    }
                }
            }
        });
    }
    free.sort();
    free.dedup();
    assert!(free.is_empty(), "{free:#?}");
}

#[test]
fn every_menu_shortcut_runs_its_own_action() {
    let mut wrong = Vec::new();
    for (preset, _) in crate::keybindings::embedded::PRESETS {
        let mut config = AppConfig::default();
        config.keybindings.preset = preset.to_string();
        config.settings.ssh_enabled = true;
        config.settings.git_enabled = true;
        config.settings.plugins_enabled = true;
        let resolver = KeybindingResolver::new(&config);
        let state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        for menu in MENUS {
            for item in get_menu_items(menu, &state, &resolver, &config.settings) {
                let (Some(action), false) = (item.action, item.shortcut.is_empty()) else {
                    continue;
                };
                let runs = resolver.resolve_for_key_string(&item.shortcut);
                if runs != Some(action) {
                    wrong.push(format!(
                        "{preset}: {action:?} shows {} -> {runs:?}",
                        item.shortcut
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "menu shortcuts that lie:\n{}",
        wrong.join("\n")
    );
}

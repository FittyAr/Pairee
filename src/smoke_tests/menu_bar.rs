//! The F9 menu bar: item hotkeys.

use crate::app::state::PopupType;
use crate::app::state::popup::Menu;
use crate::config::localization::t;
use crate::test_harness::Harness;

#[test]
fn the_redo_hotkey_runs_redo_not_delete() {
    let mut h = Harness::builder().keymap("norton").build();
    h.write("work/left/keep.txt", "x");
    h.reread().focus("keep.txt");
    // The "Files" drop-down open, then the letter marked in "Redo".
    h.state.dialogs.replace(Menu {
        active_menu_idx: 1,
        active_item_idx: Some(0),
        active_submenu_idx: None,
        active_submenu_item_idx: None,
    });
    let redo = crate::ui::hotkey::parse_hotkey(&t("menu_redo"))
        .hotkey
        .expect("Redo has a hotkey");
    h.keys(&redo.to_string());
    let shown = h.state.dialogs.iter().any(|popup| {
        matches!(popup, PopupType::Info(message) if message.0 == t("journal_nothing_to_redo"))
    });
    assert!(shown, "{:?}", h.state.dialogs.top());
    assert!(h.exists("work/left/keep.txt"));
}

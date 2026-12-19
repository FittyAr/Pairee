//! Regressions found in the December 2026 beta-tester pass (`docs/technical/beta-audit-2026-12.md`).

use crate::app::state::Screen;
use crate::test_harness::Harness;

#[test]
fn hidden_panels_keep_room_for_the_viewer() {
    let mut h = Harness::builder().keymap("norton").size(100, 30).build();
    h.write("work/left/note.txt", "visible with the panels hidden\n");
    h.reread().focus("note.txt");
    h.keys("@toggle_both_panels").render();
    // The command line sits at the bottom, not under the top row.
    let (_, row) = h.locate(if cfg!(windows) { ">" } else { "$" });
    assert!(row > 20, "command line on row {row}\n{}", h.screen_text());
    h.keys("@view");
    h.wait_until("viewer", |h| {
        matches!(h.state.screens.active(), Screen::Viewer(_))
    });
    h.render().assert_screen("visible with the panels hidden");
}

/// F7 puts the cursor on the folder it made (on `a` of a nested `a/b/c`),
/// and the nested folders are one undo step.
#[test]
fn a_new_folder_takes_the_cursor_and_one_undo_step() {
    let mut h = Harness::builder().keymap("norton").build();
    for i in 0..30 {
        h.write(&format!("work/left/f{i:02}.txt"), "x");
    }
    h.reread().focus("f00.txt");
    h.keys("F7").text("zz/b/c").keys("Enter");
    h.wait_until("cursor on the new folder", |h| h.cursor_name() == "zz");
    assert_eq!(h.state.journal.len(crate::fs::journal::Direction::Undo), 1);
}

/// Shift+F6 keeps the cursor on the renamed file, wherever it sorts now.
#[test]
fn the_cursor_follows_a_renamed_file() {
    let mut h = Harness::builder().keymap("norton").build();
    for name in ["a.txt", "b.txt", "c.txt"] {
        h.write(&format!("work/left/{name}"), "x");
    }
    h.reread().focus("a.txt");
    h.keys("@rename");
    h.text("zz").keys("Enter");
    h.wait_until("cursor on the renamed file", |h| {
        h.cursor_name() == "zz.txt"
    });
}

/// A narrow panel in the Full view leaves out the columns that do not fit
/// instead of cutting them: no size without its unit, no date cut short.
#[test]
fn a_narrow_full_view_drops_columns_instead_of_cutting_them() {
    let mut h = Harness::builder().keymap("norton").size(60, 24).build();
    h.write("work/left/big.bin", vec![0u8; 5 * 1024 * 1024]);
    h.reread();
    h.dispatch(crate::keybindings::Action::PanelViewFull);
    h.render();
    let screen = h.screen_text();
    let row = screen
        .lines()
        .find(|l| l.contains("big.bin"))
        .expect("listed");
    let left = &row[..row.chars().take(30).map(char::len_utf8).sum::<usize>()];
    assert!(
        !left.contains("5.0 ") || left.contains("5.0 MiB"),
        "size without unit: {left}"
    );
    assert!(!left.contains("/202 "), "date cut: {left}");
}

/// A search hit already on the page moves the cursor to it without
/// scrolling the first lines away, and the F4 key names the mode it
/// switches to.
#[test]
fn a_visible_search_hit_does_not_scroll_and_f4_names_the_other_mode() {
    use crate::app::state::Screen;
    let mut h = Harness::builder().keymap("norton").build();
    h.write("work/left/short.txt", "uno\ndos\naguja\n");
    h.reread().focus("short.txt").keys("@view");
    let viewer = |h: &Harness| match Some(h.state.screens.active()) {
        Some(Screen::Viewer(vw)) => (vw.scroll, vw.cursor),
        _ => panic!("viewer expected"),
    };
    h.wait_until("viewer shown", |h| h.screen_text().contains("uno"));
    h.keys("F7").text("aguja").keys("Enter");
    h.wait_until("hit", |h| viewer(h).1 == 2);
    assert_eq!(viewer(&h).0, 0, "the first lines stay in view");
    h.assert_screen("uno");

    let text = crate::config::localization::t("fkey_vw_text");
    h.keys("F4");
    h.assert_screen(&format!("4 {text}"));
}

/// Shift+F4 opens the new file in the editor, unless that is turned off.
#[test]
fn a_new_file_opens_in_the_editor_when_asked() {
    for open in [true, false] {
        let mut h = Harness::builder()
            .settings(|s| s.editor_open_new_files = open)
            .build();
        h.dispatch(crate::keybindings::Action::NewFile);
        h.text("notes.md").keys("Enter");
        assert!(h.exists("work/left/notes.md"));
        let editing = matches!(
            h.state.screens.active(),
            crate::app::state::Screen::Editor(_)
        );
        assert_eq!(editing, open, "editor_open_new_files = {open}");
    }
}

/// F1 opens the help at the part for what is on screen, and closing it
/// returns to the dialog it was pressed in.
#[test]
fn f1_opens_the_help_for_the_screen_or_the_dialog() {
    use crate::app::state::PopupType;
    use crate::app::state::popup::Help;
    let mut h = Harness::new();
    h.write("work/left/a.txt", "x");
    // On the panels: the first page, in the list.
    h.reread().focus("a.txt").keys("F1");
    let help = h.state.dialogs.top_as::<Help>().expect("help");
    assert_eq!(
        (help.mode, help.cursor_idx, help.anchor.clone()),
        (0, 0, None)
    );
    h.keys("Esc");
    // Over the copy dialog: the copy section, and back to the dialog.
    h.keys("@copy F1");
    let help = h.state.dialogs.top_as::<Help>().expect("help over copy");
    assert_eq!(help.anchor.as_deref(), Some("copy"));
    assert_eq!(help.mode, 1, "straight into the reader");
    let page = &help.docs[help.cursor_idx].1;
    assert_eq!(page.file_stem().unwrap(), "features");
    h.render();
    let line = h.state.dialogs.top_as::<Help>().unwrap().anchor_line.get();
    assert!(line.is_some_and(|l| l > 0), "the mark was found: {line:?}");
    h.keys("Esc");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::TransferPrompt(_))
    ));
    h.keys("Esc");
    // In the viewer: the viewer section.
    h.keys("@view F1");
    let help = h.state.dialogs.top_as::<Help>().expect("help in viewer");
    assert_eq!(help.anchor.as_deref(), Some("viewer"));
}

/// Ctrl+L shows the file information in the passive panel and follows the
/// cursor; with the setting off it opens the window as before.
#[test]
fn file_information_takes_the_passive_panel() {
    let mut h = Harness::builder().size(120, 30).build();
    h.write("work/left/alpha.txt", "a");
    h.write("work/left/beta.txt", "bb");
    h.write("work/right/only_right.txt", "x");
    h.reread().focus("alpha.txt").keys("@info_panel");
    assert!(!h.state.dialogs.is_open());
    h.assert_screen("File Information");
    h.assert_screen(": alpha.txt");
    if cfg!(unix) {
        h.assert_screen("Permissions");
    }
    h.assert_no_screen("only_right.txt");
    h.keys("Down");
    h.assert_screen(": beta.txt");
    h.keys("@info_panel");
    h.assert_screen("only_right.txt");

    let mut h = Harness::builder()
        .size(120, 30)
        .settings(|s| s.info_in_passive_panel = false)
        .build();
    h.write("work/left/alpha.txt", "a");
    h.reread().focus("alpha.txt").keys("@info_panel");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(crate::app::state::PopupType::InfoPanel(_))
    ));
}

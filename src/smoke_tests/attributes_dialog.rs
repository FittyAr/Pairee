//! The Attributes dialog (Ctrl+A) shows owner, group and dates, and its
//! permission boxes follow the octal mode both ways.

use crate::app::state::popup::FileAttributesDialog;
use crate::test_harness::Harness;

fn dialog(h: &mut Harness) -> FileAttributesDialog {
    h.state
        .dialogs
        .top_mut_as::<FileAttributesDialog>()
        .expect("the Attributes dialog")
        .clone()
}

#[test]
fn the_dialog_shows_the_dates_and_the_read_only_flag() {
    let mut h = Harness::new();
    h.write("work/left/a.txt", "x");
    h.reread().focus("a.txt").keys("@file_attributes");
    h.assert_screen("Accessed:");
    h.assert_screen("Modified:");
    h.assert_screen("[ ] Read-only");
    // Space on the first item toggles the flag, as `r` does.
    h.keys("Space");
    assert!(dialog(&mut h).attrs.readonly);
    h.keys("r");
    assert!(!dialog(&mut h).attrs.readonly);
}

#[cfg(unix)]
#[test]
fn the_boxes_follow_the_mode_and_save_it() {
    use std::os::unix::fs::PermissionsExt;
    let mut h = Harness::new();
    h.write("work/left/run.sh", "x");
    let path = h.left().join("run.sh");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    h.reread().focus("run.sh").keys("@file_attributes");
    h.assert_screen("Group:");
    h.assert_screen("Execute");
    // Down to the owner's read box, right twice to its execute box.
    h.keys("Down Right Right Space");
    assert_eq!(dialog(&mut h).mode_input, "744");
    h.assert_screen("> 744");
    // Typing a whole mode moves the boxes too.
    h.keys("Backspace Backspace Backspace").text("4755");
    let shown = dialog(&mut h);
    assert_eq!(
        crate::app::input_popup::file_attributes::shown_mode(&shown),
        0o4755
    );
    h.assert_screen("[x] setuid");
    // A click on the others' read box toggles it.
    let (col, row) = h.locate("Others");
    let grid_row = h
        .render()
        .screen_text()
        .lines()
        .nth(usize::from(row))
        .unwrap()
        .to_string();
    let cells: Vec<char> = grid_row.chars().collect();
    let first_box = (usize::from(col)..cells.len())
        .find(|&i| cells[i] == '[')
        .unwrap() as u16;
    h.click(first_box, row);
    assert_eq!(dialog(&mut h).mode_input, "4751");
    h.keys("Enter");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o7777;
    assert_eq!(mode, 0o4751);
}

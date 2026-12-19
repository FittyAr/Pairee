//! The drive list (Alt+F1).

use crate::test_harness::Harness;

/// The drive list (Alt+F1) shows the file system, free space and size of
/// each drive next to its path.
#[test]
fn the_drive_list_shows_the_space_of_each_drive() {
    let mut h = Harness::builder().size(140, 30).build();
    h.reread().keys("@drive_select_left");
    let dialog = h
        .state
        .dialogs
        .top_as::<crate::app::state::popup::DriveSelect>()
        .expect("the drive list")
        .clone();
    let first = dialog.volumes[0].as_ref().expect("the first drive answers");
    assert!(first.total > 0);
    let total = crate::ui::panel::helpers::format_file_size(first.total);
    h.assert_screen(&format!("of {total:>8}"));
    h.assert_screen("free of");
}

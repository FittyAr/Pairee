//! Folder sizes, the disk usage view, folder compare and synchronize
//! (left to right plan applied through the Transfer Engine).

use crate::app::state::popup::DiskUsage;
use crate::app::state::{ActivePanel, PopupType};
use crate::test_harness::Harness;

fn tree() -> Harness {
    let h = Harness::new();
    h.write("work/left/media/clip.bin", vec![0u8; 3000]);
    h.write("work/left/notes.txt", [0u8; 10]);
    h
}

#[test]
fn folder_sizes_in_the_panel() {
    let mut h = tree();
    h.reread().keys("@panel_view_full @calculate_folder_sizes");
    let media = h.left().join("media");
    let size = h.state.get_active_panel().dir_sizes.get(&media).cloned();
    assert!(size.is_some(), "size computed");
    h.assert_screen("2.9 KiB");
}

#[test]
fn disk_usage_view_navigates_and_deletes() {
    let mut h = tree();
    h.reread().keys("@disk_usage");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::DiskUsage(DiskUsage))
    ));
    h.assert_screen("media/");
    h.assert_screen("notes.txt");
    h.keys("Enter");
    assert_eq!(h.state.disk_usage.current_path(), h.left().join("media"));
    h.assert_screen("clip.bin");
    // Delete goes through the regular confirmation, over the view.
    h.keys("Delete");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::ConfirmDelete(_))
    ));
    h.keys("Enter");
    h.wait_until("delete from the view", |h| {
        !h.exists("work/left/media/clip.bin")
    });
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::DiskUsage(DiskUsage))
    ));
    h.assert_no_screen("clip.bin");
    h.keys("Backspace Esc");
    assert!(h.state.dialogs.is_empty());
}

/// left: new.txt, both.txt (newer); right: both.txt (older), extra.txt.
fn two_sides() -> Harness {
    let h = Harness::new();
    let older = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
    h.write("work/left/new.txt", "new");
    h.write("work/left/both.txt", "left version");
    let right = h.write("work/right/both.txt", "old");
    crate::fs::set_modified(&right, older).unwrap();
    h.write("work/right/extra.txt", "extra");
    h
}

#[test]
fn compare_selects_the_differences() {
    let mut h = two_sides();
    h.reread().keys("@compare_folder");
    h.wait_until("compare result", |h| {
        matches!(
            h.state.dialogs.top(),
            Some(PopupType::CompareFoldersResult(_))
        )
    });
    let left = h.state.panels.side(ActivePanel::Left);
    assert!(left.selected_paths.contains(&h.left().join("new.txt")));
    assert!(left.selected_paths.contains(&h.left().join("both.txt")));
    let right = h.state.panels.side(ActivePanel::Right);
    assert!(right.selected_paths.contains(&h.right().join("extra.txt")));
    assert!(right.selected_paths.contains(&h.right().join("both.txt")));
}

/// With "Folder compare tags both panels" off only the left one is tagged.
#[test]
fn compare_can_leave_the_right_panel_untagged() {
    let mut h = two_sides();
    h.state.prefs.compare_mark_both_panels = false;
    h.reread().keys("@compare_folder");
    h.wait_until("compare result", |h| {
        matches!(
            h.state.dialogs.top(),
            Some(PopupType::CompareFoldersResult(_))
        )
    });
    assert_eq!(
        h.state.panels.side(ActivePanel::Left).selected_paths.len(),
        2
    );
    assert!(
        h.state
            .panels
            .side(ActivePanel::Right)
            .selected_paths
            .is_empty()
    );
}

#[test]
fn sync_left_to_right_applies_the_plan() {
    let mut h = two_sides();
    h.reread().keys("@sync_dirs");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::SyncDirs(_))
    ));
    // Default direction left → right; Enter on the mask runs the compare.
    h.keys("Down*3 Enter");
    h.wait_until("review", |h| match h.state.dialogs.top() {
        Some(PopupType::SyncDirs(dialog)) => dialog.review.is_some(),
        _ => false,
    });
    h.assert_screen("new.txt");
    h.keys("Enter y");
    h.wait_until("sync jobs", |h| {
        h.read("work/right/both.txt") == b"left version"
    });
    assert_eq!(h.read("work/right/new.txt"), b"new");
    assert!(
        h.exists("work/right/extra.txt"),
        "left to right keeps extras"
    );
}

/// The results list shows `name` as a compare row (`name | status`); the
/// right panel behind the dialog may show the bare name.
fn compare_row_shown(h: &Harness, name: &str) -> bool {
    h.screen_text()
        .lines()
        .any(|line| line.contains(name) && line.contains(" | "))
}

fn compare_cursor(h: &Harness) -> usize {
    match h.state.dialogs.top() {
        Some(PopupType::CompareFoldersResult(result)) => result.cursor_idx,
        other => panic!("compare result expected, got {other:?}"),
    }
}

#[test]
fn compare_results_can_be_walked_past_the_first_screen() {
    let mut h = Harness::builder().size(100, 24).build();
    for i in 0..40 {
        h.write(&format!("work/left/file{i:02}.txt"), "x");
    }
    h.write("work/right/zz_only_right.txt", "x");
    h.reread().keys("@compare_folder");
    h.wait_until("compare result", |h| {
        matches!(
            h.state.dialogs.top(),
            Some(PopupType::CompareFoldersResult(_))
        )
    });
    assert!(!compare_row_shown(&h, "zz_only_right.txt"));
    h.keys("Down Down");
    assert_eq!(compare_cursor(&h), 2);
    h.keys("PageDown");
    assert_eq!(compare_cursor(&h), 12);
    // The last entry, not in the first screen, comes into view.
    h.keys("End");
    assert_eq!(compare_cursor(&h), 40);
    assert!(compare_row_shown(&h, "zz_only_right.txt"));
    h.keys("Home");
    assert_eq!(compare_cursor(&h), 0);
    assert!(!compare_row_shown(&h, "zz_only_right.txt"));
    // The mouse wheel over the list moves through it too.
    h.render().wheel(50, 12, true);
    assert!(compare_cursor(&h) > 0);
    h.keys("Esc");
    assert!(h.state.dialogs.is_empty());
}

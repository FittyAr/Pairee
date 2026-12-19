//! Single-item file operations: make folder, rename, delete (permanent and
//! to the trash) and undo / redo of the journal.

use crate::app::state::PopupType;
use crate::test_harness::Harness;

const KEYMAPS: [&str; 2] = ["norton", "vscode"];

/// Clears the focused one-line field of a dialog.
fn clear_field(h: &mut Harness, len: usize) {
    h.keys(&format!("End Backspace*{len}"));
}

#[test]
fn make_folder() {
    for keymap in KEYMAPS {
        let mut h = Harness::builder().keymap(keymap).build();
        h.keys("@mkdir");
        assert!(
            matches!(h.state.dialogs.top(), Some(PopupType::MkDirPrompt(_))),
            "{keymap}"
        );
        h.text("nueva carpeta").keys("Enter");
        assert!(h.state.dialogs.is_empty(), "{keymap}");
        assert!(h.left().join("nueva carpeta").is_dir(), "{keymap}");
        h.assert_screen("nueva carpeta");
    }
}

/// UI-03: "Process multiple names" makes one folder per `;`-separated name.
#[test]
fn make_several_folders_at_once() {
    let mut h = Harness::new();
    h.keys("@mkdir");
    h.text("one; two").keys("Down Space Enter");
    assert!(h.state.dialogs.is_empty());
    assert!(h.left().join("one").is_dir());
    assert!(h.left().join("two").is_dir());
}

/// QA-03: a nested path makes every missing folder; one undo removes
/// them all (it was one operation).
#[test]
fn make_nested_folders_then_undo() {
    let mut h = Harness::new();
    h.keys("@mkdir");
    h.text("X1/Y2").keys("Enter");
    assert!(h.state.dialogs.is_empty(), "{:?}", h.state.dialogs.top());
    assert!(h.left().join("X1").join("Y2").is_dir());

    assert_eq!(h.state.journal.len(crate::fs::journal::Direction::Undo), 1);
    h.keys("@undo_file_operation Enter");
    h.wait_until("undo of X1/Y2", |h| !h.left().join("X1").exists());
    // Redo makes both again.
    h.keys("@redo_file_operation Enter");
    h.wait_until("redo of X1/Y2", |h| h.left().join("X1").join("Y2").is_dir());
}

/// QA-19: "Print file" is never silent: with only a folder under the
/// cursor it says there is nothing to print.
#[test]
fn print_file_on_a_folder_says_why() {
    let mut h = Harness::new();
    std::fs::create_dir(h.left().join("dir")).unwrap();
    h.reread().focus("dir").keys("@print_file");
    match h.state.dialogs.top() {
        Some(PopupType::Error(_)) => {}
        other => panic!("expected an error, got {other:?}"),
    }
    assert!(!h.state.vfs_op.is_running());
}

/// QA-03: a folder that exists is reported as such, without offering to
/// retry as administrator.
#[test]
fn make_an_existing_folder_says_it_exists() {
    let mut h = Harness::new();
    std::fs::create_dir(h.left().join("sub1")).unwrap();
    h.reread().keys("@mkdir");
    h.text("sub1").keys("Enter");
    match h.state.dialogs.top() {
        Some(PopupType::Error(_)) => {}
        other => panic!("expected an error, got {other:?}"),
    }
    h.assert_screen("sub1");
}

#[test]
fn rename_then_undo_and_redo() {
    for keymap in KEYMAPS {
        let mut h = Harness::builder().keymap(keymap).build();
        h.write("work/left/old.txt", "x");
        h.reread().focus("old.txt").keys("@rename");
        h.assert_screen("old.txt");
        clear_field(&mut h, "old.txt".len());
        h.text("new.txt").keys("Enter");
        assert!(h.exists("work/left/new.txt"), "{keymap}");
        assert!(!h.exists("work/left/old.txt"), "{keymap}");

        h.keys("@undo_file_operation");
        assert!(
            matches!(h.state.dialogs.top(), Some(PopupType::ConfirmUndo(_))),
            "{keymap}"
        );
        h.keys("Enter");
        h.wait_until("undo of the rename", |h| h.exists("work/left/old.txt"));
        assert!(!h.exists("work/left/new.txt"));

        h.keys("@redo_file_operation Enter");
        h.wait_until("redo of the rename", |h| h.exists("work/left/new.txt"));
        assert!(!h.exists("work/left/old.txt"));
    }
}

#[test]
fn permanent_delete_asks_first() {
    for keymap in KEYMAPS {
        let mut h = Harness::builder().keymap(keymap).build();
        h.write("work/left/doomed.txt", "x");
        h.reread().focus("doomed.txt").keys("@delete");
        assert!(
            matches!(h.state.dialogs.top(), Some(PopupType::ConfirmDelete(_))),
            "{keymap}"
        );
        h.assert_screen("doomed.txt");
        // Esc and the Cancel button keep the file.
        h.keys("Esc");
        assert!(h.exists("work/left/doomed.txt"));
        h.keys("@delete Right Enter");
        assert!(h.exists("work/left/doomed.txt"));
        assert!(h.state.dialogs.is_empty());
        // Enter on [Delete] removes it.
        h.keys("@delete Enter");
        h.wait_until("delete", |h| !h.exists("work/left/doomed.txt"));
        h.reread();
        assert!(!h.names().contains(&"doomed.txt".to_string()));
    }
}

/// Trash restore needs `trash::os_limited` (Windows, Freedesktop).
#[cfg(any(
    target_os = "windows",
    all(
        unix,
        not(target_os = "macos"),
        not(target_os = "ios"),
        not(target_os = "android")
    )
))]
#[test]
fn delete_to_trash_then_undo_and_redo() {
    let mut h = Harness::builder()
        .settings(|s| s.delete_to_recycle_bin = true)
        .build();
    if !crate::fs::journal::trash::trash_round_trips_in(&h.left()) {
        eprintln!("skipped: no usable trash for {}", h.left().display());
        return;
    }
    let name = format!("pairee-smoke-{}.txt", uuid::Uuid::new_v4());
    let rel = format!("work/left/{name}");
    h.write(&rel, "keep me");
    h.reread().focus(&name).keys("@delete Enter");
    h.wait_until("trash", |h| !h.exists(&rel) || h.state.dialogs.is_open());
    if h.exists(&rel) {
        // No usable trash for this folder (e.g. a tmpfs without .Trash).
        return;
    }
    h.keys("@undo_file_operation Enter");
    h.wait_until("restore from the trash", |h| h.exists(&rel));
    assert_eq!(h.read(&rel), b"keep me");

    h.keys("@redo_file_operation Enter");
    h.wait_until("trash again", |h| !h.exists(&rel));
    // Leave nothing in the user's trash.
    h.keys("@undo_file_operation Enter");
    h.wait_until("restore again", |h| h.exists(&rel));
}

/// Deleting a folder the user may not remove (its parent is read-only)
/// says which path was refused and why, and offers to retry with
/// administrator rights; Esc leaves everything in place. Root ignores the
/// permissions, so the test skips as root.
#[cfg(unix)]
#[test]
fn a_refused_delete_says_why_and_offers_the_elevated_retry() {
    use std::os::unix::fs::PermissionsExt;
    if crate::fs::is_elevated() {
        return;
    }
    let mut h = Harness::new();
    h.write("work/left/locked/victim/f.txt", "x");
    let locked = h.left().join("locked");
    h.reread().focus("locked").keys("Enter");
    h.wait_until("inside locked", |h| {
        h.names().contains(&"victim".to_string())
    });
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    struct Restore(std::path::PathBuf);
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }
    let _restore = Restore(locked.clone());

    h.focus("victim").keys("@delete Enter");
    h.wait_until("the refusal", |h| h.state.dialogs.is_open());
    match h.state.dialogs.top() {
        Some(PopupType::ConfirmRetryAsAdmin(retry)) => {
            assert_eq!(retry.paths, [locked.join("victim")]);
            let crate::app::state::AdminOpKind::Delete { reason } = &retry.op_kind else {
                panic!("not a delete: {:?}", retry.op_kind);
            };
            assert!(reason.contains("victim"), "{reason}");
            assert!(reason.contains("ermission denied"), "{reason}");
        }
        other => panic!("expected the elevated retry, got {other:?}"),
    }
    h.assert_screen("victim");
    h.keys("Esc");
    assert!(h.state.dialogs.is_empty());
    assert!(locked.join("victim").join("f.txt").exists());
}

/// A folder of the left panel made read-only (0555) for as long as it
/// lives, as a folder of root's looks to a user; the left panel shows it.
#[cfg(unix)]
struct ReadOnly(std::path::PathBuf);

#[cfg(unix)]
impl ReadOnly {
    fn enter(h: &mut Harness, name: &str, file: &str) -> Self {
        use std::os::unix::fs::PermissionsExt;
        h.write(&format!("work/left/{name}/{file}"), "x");
        let folder = h.left().join(name);
        h.reread().focus(name).keys("Enter");
        h.wait_until("inside the folder", |h| {
            h.names().contains(&file.to_string())
        });
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
        crate::app::input_popup::confirm_dialogs::ELEVATED.take();
        Self(folder)
    }
}

#[cfg(unix)]
impl Drop for ReadOnly {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

/// The elevations asked for since the last call (tests never run sudo).
#[cfg(unix)]
fn elevated() -> Vec<crate::app::state::AdminOpKind> {
    crate::app::input_popup::confirm_dialogs::ELEVATED.take()
}

/// QA-25: a rename the system refuses is repeated as administrator at
/// once with "Request administrator rights: For modification" on, and
/// offered (Enter repeats it) with it off. It was the other way round.
#[cfg(unix)]
#[test]
fn a_refused_rename_is_elevated_as_the_setting_says() {
    use crate::app::state::AdminOpKind;
    if crate::fs::is_elevated() {
        return;
    }
    for auto in [true, false] {
        let mut h = Harness::builder()
            .settings(|s| s.req_admin_modification = auto)
            .build();
        let locked = ReadOnly::enter(&mut h, "locked", "root.txt");
        h.focus("root.txt").keys("@rename");
        clear_field(&mut h, "root.txt".len());
        h.text("renamed.txt").keys("Enter");
        if !auto {
            assert!(elevated().is_empty(), "asked first");
            match h.state.dialogs.top() {
                Some(PopupType::ConfirmRetryAsAdmin(_)) => {}
                other => panic!("expected the elevated retry, got {other:?}"),
            }
            h.keys("Enter");
        }
        assert!(h.state.dialogs.is_empty(), "{:?}", h.state.dialogs.top());
        match elevated().as_slice() {
            [AdminOpKind::Rename { src, target }] => {
                assert_eq!(src, &locked.0.join("root.txt"));
                assert_eq!(target, &locked.0.join("renamed.txt"));
            }
            other => panic!("auto={auto}: expected one elevated rename, got {other:?}"),
        }
    }
}

/// QA-25: with "admin for modification" on, a refused permanent delete is
/// repeated as administrator at once instead of being offered.
#[cfg(unix)]
#[test]
fn a_refused_delete_is_elevated_at_once_with_admin_modification_on() {
    use crate::app::state::AdminOpKind;
    if crate::fs::is_elevated() {
        return;
    }
    let mut h = Harness::builder()
        .settings(|s| s.req_admin_modification = true)
        .build();
    let locked = ReadOnly::enter(&mut h, "locked", "root.txt");
    h.focus("root.txt").keys("@delete Enter");
    h.wait_until("the elevated delete", |h| {
        h.state
            .transfer
            .as_ref()
            .is_some_and(|t| !t.engine.queue.has_active())
            && !crate::app::input_popup::confirm_dialogs::ELEVATED.with(|e| e.borrow().is_empty())
    });
    match elevated().as_slice() {
        [AdminOpKind::Delete { reason }] => assert!(reason.contains("root.txt"), "{reason}"),
        other => panic!("expected one elevated delete, got {other:?}"),
    }
    assert!(
        !matches!(
            h.state.dialogs.top(),
            Some(PopupType::ConfirmRetryAsAdmin(_))
        ),
        "not asked"
    );
    assert!(locked.0.join("root.txt").exists());
}

/// QA-25: a copy (or move) into a folder the user may not write offers to
/// repeat it as administrator, and the error names the destination that
/// refused the file, not the source.
#[cfg(unix)]
#[test]
fn a_refused_copy_names_the_destination_and_offers_the_elevated_retry() {
    use crate::app::state::AdminOpKind;
    use std::os::unix::fs::PermissionsExt;
    if crate::fs::is_elevated() {
        return;
    }
    for moving in [false, true] {
        let mut h = Harness::new();
        h.write("work/left/mine.txt", "data");
        let target = h.right().join("root-only");
        std::fs::create_dir(&target).unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o555)).unwrap();
        let _restore = ReadOnly(target.clone());
        h.keys("Tab").reread().focus("root-only").keys("Enter");
        h.wait_until("inside root-only", |h| {
            h.state.get_active_panel().current_path == target
        });
        h.keys("Tab").reread().focus("mine.txt");
        h.keys(if moving { "@move Enter" } else { "@copy Enter" });
        h.wait_until("the refusal", |h| {
            matches!(
                h.state.dialogs.top(),
                Some(PopupType::ConfirmRetryAsAdmin(_) | PopupType::Error(_))
            )
        });
        let Some(PopupType::ConfirmRetryAsAdmin(retry)) = h.state.dialogs.top() else {
            panic!(
                "expected the elevated retry, got {:?}",
                h.state.dialogs.top()
            );
        };
        let AdminOpKind::Transfer {
            moving: was_move,
            pairs,
            reason,
            ..
        } = &retry.op_kind
        else {
            panic!("not a transfer: {:?}", retry.op_kind);
        };
        assert_eq!(*was_move, moving);
        let src = h.left().join("mine.txt");
        let dst = target.join("mine.txt");
        assert_eq!(pairs, &[(src.clone(), dst.clone())]);
        assert!(reason.contains(&*dst.to_string_lossy()), "{reason}");
        assert!(reason.contains("ermission denied"), "{reason}");
        h.keys("Enter");
        assert!(matches!(
            elevated().as_slice(),
            [AdminOpKind::Transfer { .. }]
        ));
        assert!(src.exists(), "nothing moved without the helper");
    }
}

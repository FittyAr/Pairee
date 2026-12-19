//! Copy / move through the shared transfer dialog (with the conflict
//! prompt) and the multi-rename tool.

use crate::app::state::PopupType;
use crate::app::state::popup::TransferPanel;
use crate::test_harness::Harness;

#[test]
fn copy_move_and_conflict_prompt() {
    for keymap in ["norton", "vscode"] {
        let mut h = Harness::builder().keymap(keymap).build();
        h.write("work/left/a.txt", "first");
        h.write("work/left/b.txt", "move me");
        h.reread().focus("a.txt").keys("@copy");
        assert!(
            matches!(h.state.dialogs.top(), Some(PopupType::TransferPrompt(_))),
            "{keymap}"
        );
        h.assert_screen("a.txt");
        h.keys("Enter");
        h.wait_until("copy", |h| h.exists("work/right/a.txt"));
        assert_eq!(h.read("work/right/a.txt"), b"first");

        // Copying again over a changed file asks what to do.
        h.write("work/left/a.txt", "second");
        h.focus("a.txt").keys("@copy Enter");
        h.wait_until("conflict prompt", |h| {
            h.state
                .transfer
                .as_ref()
                .is_some_and(|t| t.active_conflict_info.is_some())
        });
        assert!(matches!(
            h.state.dialogs.top(),
            Some(PopupType::TransferPanel(TransferPanel))
        ));
        h.keys("o");
        h.wait_until("overwrite", |h| h.read("work/right/a.txt") == b"second");

        h.keys("Esc");
        h.reread().focus("b.txt").keys("@move Enter");
        h.wait_until("move", |h| {
            h.exists("work/right/b.txt") && !h.exists("work/left/b.txt")
        });
        assert_eq!(h.read("work/right/b.txt"), b"move me");
    }
}

#[test]
fn conflict_skip_keeps_the_target() {
    let mut h = Harness::new();
    h.write("work/left/same.txt", "new");
    h.write("work/right/same.txt", "old");
    h.reread().focus("same.txt").keys("@copy Enter");
    h.wait_until("conflict prompt", |h| {
        h.state
            .transfer
            .as_ref()
            .is_some_and(|t| t.active_conflict_info.is_some())
    });
    h.keys("s");
    h.settle();
    assert_eq!(h.read("work/right/same.txt"), b"old");
}

#[test]
fn multi_rename_with_mask_preview_and_run() {
    let mut h = Harness::new();
    for name in ["b.jpg", "a.jpg", "c.jpg"] {
        h.write(&format!("work/left/{name}"), name);
    }
    h.reread().focus("a.jpg");
    // Select the three pictures (Insert selects and moves down).
    h.keys("Insert*3 @multi_rename_tool");
    let Some(PopupType::MultiRename(dialog)) = h.state.dialogs.top() else {
        panic!("multi-rename dialog expected\n{}", h.screen_text());
    };
    assert_eq!(dialog.sources.len(), 3);
    // Name mask: "photo_" + 2-digit counter.
    h.keys("End Backspace*10").text("photo_[C]");
    h.keys("Down*9 End Backspace*3").text("2");
    h.assert_screen("photo_01.jpg");
    h.assert_screen("photo_03.jpg");
    h.keys("Down Enter");
    h.wait_until("renames", |h| h.exists("work/left/photo_03.jpg"));
    for (n, original) in ["a.jpg", "b.jpg", "c.jpg"].iter().enumerate() {
        let renamed = format!("work/left/photo_{:02}.jpg", n + 1);
        assert_eq!(h.read(&renamed), original.as_bytes());
    }
}

/// A copy or move untags the entries it transferred, as Far and mc do;
/// an entry skipped at a conflict stays tagged, so the user sees what is
/// left.
#[test]
fn a_finished_copy_untags_what_it_copied() {
    let mut h = Harness::new();
    h.write("work/left/a.txt", "a");
    h.write("work/left/b.txt", "b");
    h.write("work/left/same.txt", "new");
    h.write("work/right/same.txt", "old");
    h.reread().focus("a.txt").keys("Insert*3");
    let tagged = |h: &Harness| {
        let mut names: Vec<String> = h
            .state
            .get_active_panel()
            .selected_paths
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    assert_eq!(tagged(&h), ["a.txt", "b.txt", "same.txt"]);

    h.keys("@copy Enter");
    h.wait_until("conflict prompt", |h| {
        h.state
            .transfer
            .as_ref()
            .is_some_and(|t| t.active_conflict_info.is_some())
    });
    h.keys("s");
    h.wait_until("the copy", |h| {
        h.exists("work/right/a.txt") && h.exists("work/right/b.txt")
    });
    h.wait_until("the untagging", |h| tagged(h) == ["same.txt"]);
    assert_eq!(h.read("work/right/same.txt"), b"old");

    // A move of what is still tagged, overwriting this time, untags it.
    h.keys("Esc");
    assert_eq!(tagged(&h), ["same.txt"], "Esc keeps the tags");
    h.keys("@move Enter");
    h.wait_until("conflict prompt", |h| {
        h.state
            .transfer
            .as_ref()
            .is_some_and(|t| t.active_conflict_info.is_some())
    });
    h.keys("o");
    h.wait_until("move", |h| !h.exists("work/left/same.txt"));
    h.wait_until("the untagging", |h| tagged(h).is_empty());
    assert_eq!(h.read("work/right/same.txt"), b"new");
}

#[test]
fn the_transfer_engine_closes_when_done_only_if_asked() {
    for close in [false, true] {
        let mut h = Harness::builder()
            .settings(|s| s.transfer.close_panel_when_done = close)
            .build();
        h.write("work/left/same.txt", "new");
        h.write("work/right/same.txt", "old");
        h.reread().focus("same.txt").keys("@copy Enter");
        h.wait_until("conflict prompt", |h| {
            h.state
                .transfer
                .as_ref()
                .is_some_and(|t| t.active_conflict_info.is_some())
        });
        h.keys("o");
        h.wait_until("overwrite", |h| h.read("work/right/same.txt") == b"new");
        h.settle();
        let open = h
            .state
            .dialogs
            .iter()
            .any(|d| matches!(d, PopupType::TransferPanel(_)));
        assert_eq!(open, !close, "close_panel_when_done = {close}");
    }
}

#[test]
fn skip_identical_skips_every_identical_file_and_still_asks_for_others() {
    let mut h = Harness::new();
    for name in ["a.txt", "b.txt", "c.txt"] {
        h.write(&format!("work/left/{name}"), "same");
    }
    let conflict = |h: &Harness| {
        h.state
            .transfer
            .as_ref()
            .and_then(|t| t.active_conflict_info.clone())
    };
    h.reread().focus("a.txt").keys("Insert*3 @copy Enter");
    // Every job finished: nothing writes c.txt any more.
    h.wait_until("first copy", |h| {
        h.state.transfer.as_ref().is_some_and(|t| {
            let jobs = t.engine.queue.get_all();
            !jobs.is_empty()
                && jobs
                    .iter()
                    .all(crate::fs::transfer::job::TransferJob::is_terminal)
        })
    });
    h.settle();
    // c.txt changes in the destination: no longer identical.
    h.write("work/right/c.txt", "changed");
    h.keys("Esc")
        .reread()
        .focus("a.txt")
        .keys("Insert*3 @copy Enter");
    // The files may be asked about in any order: [i] answers the first
    // identical one, the others are then skipped without a question, while
    // the changed c.txt is still asked about.
    let mut asked = Vec::new();
    while asked.len() < 3 {
        h.wait_until("a question", |h| {
            conflict(h).is_some_and(|(_, file, _)| !asked.contains(&file))
                || h.state.transfer.as_ref().is_some_and(|t| {
                    t.engine
                        .queue
                        .get_all()
                        .iter()
                        .all(crate::fs::transfer::job::TransferJob::is_terminal)
                })
        });
        let Some((_, file, info)) = conflict(&h).filter(|(_, file, _)| !asked.contains(file))
        else {
            break;
        };
        assert_eq!(info.identical, !file.ends_with("c.txt"), "{file:?}");
        if info.identical {
            h.assert_screen("[i] Skip identical");
            h.keys("i");
        } else {
            h.assert_no_screen("[i] Skip identical");
            h.keys("s");
        }
        asked.push(file);
    }
    h.settle();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(h.read("work/right/c.txt"), b"changed");
}

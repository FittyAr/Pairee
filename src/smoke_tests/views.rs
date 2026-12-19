//! Views over the panels' files: the branch view, folder jumps (list and
//! `z`), Compare files and the duplicate finder.

use crate::app::state::PopupType;
use crate::app::state::popup::{
    CompareStatus, DupeOptionsPrompt, DuplicatesView, FileCompareView, FolderJump,
};
use crate::config::localization::t;
use crate::test_harness::Harness;
use std::path::Path;

/// The tree view opens at once and gets its folders from a background read.
#[test]
fn tree_view_reads_its_folders_in_the_background() {
    use crate::app::state::popup::TreeView;
    let mut h = Harness::new();
    h.mkdir("work/left/sub/deep");
    h.reread();
    let root = h.left();
    let caller = crate::app::state::types::TreeViewCaller::Panel(h.state.panels.active);
    crate::app::dialog_loads::open_tree(&mut h.state, root, caller, false);
    let tree = h.state.dialogs.top_as::<TreeView>().expect("tree view");
    assert!(tree.loading && tree.nodes.is_empty(), "nothing read yet");
    h.render().assert_screen(&t("tree_view_loading"));
    h.settle();
    let tree = h.state.dialogs.top_as::<TreeView>().expect("tree view");
    assert!(!tree.loading);
    let names: Vec<&str> = tree.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["..", "left", "sub", "deep"]);
    assert_eq!(tree.cursor_idx, 1, "the cursor starts on the root");
}

/// The tree lists folders only, and goes up from its root: Backspace or
/// Enter on `..` show the tree of the folder above, the cursor on the
/// folder it came from.
#[test]
fn the_tree_lists_folders_and_goes_up() {
    use crate::app::state::popup::TreeView;
    let mut h = Harness::new();
    h.mkdir("work/left/sub");
    h.write("work/left/file.txt", "x");
    h.write("work/left/sub/inner.txt", "x");
    h.reread().keys("@tree_view");
    h.settle();
    let names = |h: &Harness| -> Vec<String> {
        let tree = h.state.dialogs.top_as::<TreeView>().expect("tree view");
        tree.nodes.iter().map(|n| n.name.clone()).collect()
    };
    assert_eq!(names(&h), ["..", "left", "sub"], "no files");

    h.keys("Backspace");
    h.settle();
    let tree = h.state.dialogs.top_as::<TreeView>().expect("tree view");
    assert_eq!(tree.root, h.root().join("work"));
    assert_eq!(tree.nodes[tree.cursor_idx].path, h.left());
    assert!(names(&h).contains(&"right".to_string()), "{:?}", names(&h));

    let ups = tree.cursor_idx;
    h.keys(&"Up ".repeat(ups)).keys("Enter");
    h.settle();
    let tree = h.state.dialogs.top_as::<TreeView>().expect("tree view");
    assert_eq!(tree.root, h.root().to_path_buf(), "Enter on .. goes up");
    assert_eq!(tree.nodes[tree.cursor_idx].path, h.root().join("work"));
}

/// F10 in the Copy dialog: a folder tree that can go above the
/// destination; Enter fills the destination with the chosen folder.
#[test]
fn the_copy_dialog_tree_can_pick_a_folder_above_the_destination() {
    use crate::app::state::popup::TreeView;
    let mut h = Harness::new();
    h.write("work/left/a.txt", "a");
    h.mkdir("work/other");
    h.reread().focus("a.txt").keys("@copy F10");
    h.settle();
    let tree = h.state.dialogs.top_as::<TreeView>().expect("tree view");
    assert_eq!(tree.root, h.right());
    h.keys("Backspace");
    h.settle();
    let tree = h.state.dialogs.top_as::<TreeView>().expect("tree view");
    let other = tree
        .nodes
        .iter()
        .position(|n| n.name == "other")
        .expect("a sibling of the destination");
    let up = other as i64 - tree.cursor_idx as i64;
    let key = if up > 0 { "Down " } else { "Up " };
    h.keys(&key.repeat(up.unsigned_abs() as usize))
        .keys("Enter");
    let prompt = h
        .state
        .dialogs
        .top_as::<crate::app::state::CopyMovePromptState>()
        .expect("back in the copy dialog");
    assert_eq!(
        prompt.input.text(),
        h.root().join("work").join("other").to_string_lossy()
    );
}

/// The user menu reads `usermenu.toml` when it opens.
#[test]
fn the_user_menu_reads_its_commands_when_it_opens() {
    use crate::app::state::popup::UserMenu;
    let mut h = Harness::new();
    std::fs::write(
        h.config_dir().join("usermenu.toml"),
        "[commands]\nX = \"echo hi\"\n",
    )
    .unwrap();
    h.keys("@user_menu");
    let menu = h.state.dialogs.top_as::<UserMenu>().expect("user menu");
    assert_eq!(menu.items[0].command.as_deref(), Some("echo hi"));
    h.render().assert_screen("echo hi");
}

/// `a/b/c` with the platform's separator, as the branch view names files.
fn rel(path: &str) -> String {
    Path::new(path)
        .to_string_lossy()
        .replace('/', std::path::MAIN_SEPARATOR_STR)
}

#[test]
fn branch_view_lists_the_subtree_flat_and_works_with_file_operations() {
    let mut h = Harness::new();
    h.write("work/left/top.txt", "1");
    h.write("work/left/a/b/deep.txt", "22");
    h.write("work/left/a/one.rs", "333");
    h.reread().keys("@branch_view");
    h.settle();
    let names = h.names();
    for name in ["top.txt", "a/b/deep.txt", "a/one.rs"] {
        assert!(names.contains(&rel(name)), "{name} in {names:?}");
    }
    assert!(!names.contains(&"a".to_string()), "folders are not listed");
    let title = crate::ui::panel::helpers::build_panel_title(
        h.state.get_active_panel(),
        &h.ctx.config.settings,
    );
    assert!(title.contains(&t("panel_branch_view")), "{title}");

    // F5 copies the file itself (flat) to the other panel.
    h.focus(&rel("a/b/deep.txt")).keys("@copy Enter");
    h.wait_until("copy from the branch view", |h| {
        h.exists("work/right/deep.txt")
    });

    // Renaming keeps the file in its folder.
    h.focus(&rel("a/one.rs")).keys("@rename");
    if let Some(PopupType::RenamePrompt(prompt)) = h.state.dialogs.top() {
        assert_eq!(prompt.original, "one.rs");
    } else {
        panic!("rename prompt expected");
    }
    h.keys("Esc");

    // The action again goes back to the normal listing.
    h.keys("@branch_view");
    h.settle();
    assert!(h.names().contains(&"a".to_string()));
    assert!(!h.names().contains(&rel("a/one.rs")));
}

#[test]
fn leaving_the_folder_ends_the_branch_view() {
    let mut h = Harness::new();
    h.write("work/left/a/x.txt", "1");
    h.reread().keys("@branch_view");
    h.settle();
    assert!(h.state.get_active_panel().branch_view);
    h.keys("@go_parent");
    h.settle();
    assert!(!h.state.get_active_panel().branch_view);
}

#[test]
fn folder_jump_list_and_z_go_to_frequent_folders() {
    let mut h = Harness::new();
    h.mkdir("work/left/projects/media");
    h.mkdir("work/left/other");
    let start = h.left();
    let media = start.join("projects").join("media");
    // Visit the folders (each visit raises its frecency).
    for _ in 0..2 {
        h.text(&format!("cd {}", media.display())).keys("Enter");
        h.text(&format!("cd {}", start.display())).keys("Enter");
    }
    h.text("cd other").keys("Enter");
    h.settle();

    h.keys("@folder_jump");
    assert!(h.state.dialogs.top_as::<FolderJump>().is_some());
    h.text("med").keys("Enter");
    h.settle();
    assert_eq!(h.state.get_active_panel().current_path, media);

    h.text(&format!("cd {}", start.display())).keys("Enter");
    h.text("z proj med").keys("Enter");
    h.settle();
    assert_eq!(h.state.get_active_panel().current_path, media);

    h.text("z nothing-like-this").keys("Enter");
    assert!(matches!(h.state.dialogs.top(), Some(PopupType::Info(_))));
}

#[test]
fn folder_jump_list_hides_folders_that_are_gone() {
    let mut h = Harness::new();
    h.mkdir("work/left/kept");
    h.mkdir("work/left/doomed");
    let start = h.left();
    for name in ["kept", "doomed"] {
        h.text(&format!("cd {}", start.join(name).display()))
            .keys("Enter");
        h.text(&format!("cd {}", start.display())).keys("Enter");
    }
    std::fs::remove_dir(start.join("doomed")).unwrap();

    h.keys("@folder_jump");

    let jump = h.state.dialogs.top_as::<FolderJump>().unwrap();
    assert!(jump.items.contains(&start.join("kept")), "{:?}", jump.items);
    assert!(
        !jump.items.contains(&start.join("doomed")),
        "{:?}",
        jump.items
    );
    assert!(
        h.state
            .frecency
            .ranked("doomed", crate::config::frecency::now())
            .is_empty(),
        "forgotten, not only hidden"
    );
}

#[test]
fn compare_files_shows_a_diff_or_hashes() {
    let mut h = Harness::new();
    h.write("work/left/a.txt", "one\ntwo\nthree\n");
    h.write("work/right/a.txt", "one\n2\nthree\n");
    h.reread()
        .focus("a.txt")
        .keys("Tab")
        .focus("a.txt")
        .keys("Tab");
    h.keys("@compare_files");
    h.settle();
    let view = h.state.dialogs.top_as::<FileCompareView>().expect("view");
    assert_eq!(view.status, CompareStatus::Text);
    assert_eq!(view.viewer.doc.stats(), (1, 1));
    h.assert_screen("-two");
    h.keys("Tab");
    h.assert_screen("│");
    h.keys("Esc");
    assert!(h.state.dialogs.is_empty());

    h.write("work/left/b.bin", [0u8, 1, 2]);
    h.write("work/right/b.bin", [0u8, 1, 2]);
    h.reread()
        .focus("b.bin")
        .keys("Tab")
        .focus("b.bin")
        .keys("Tab");
    h.keys("@compare_files");
    h.settle();
    let view = h.state.dialogs.top_as::<FileCompareView>().expect("view");
    assert!(matches!(&view.status, CompareStatus::Binary(b) if b.identical));
    h.assert_screen(&t("compare_files_binary_identical"));
}

#[test]
fn duplicate_finder_marks_and_deletes_copies() {
    let mut h = Harness::new();
    for name in ["a.txt", "b.txt", "c.txt"] {
        h.write(&format!("work/left/{name}"), "same contents");
    }
    h.write("work/left/unique.txt", "something else");
    h.reread().keys("@find_duplicates");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::DupeOptionsPrompt(_))
    ));
    // ← / → step the hash algorithm both ways.
    let algorithm = |h: &Harness| {
        h.state
            .dialogs
            .top_as::<DupeOptionsPrompt>()
            .unwrap()
            .algorithm
    };
    let first = algorithm(&h);
    h.keys("Down Right");
    assert_eq!(algorithm(&h), first.next());
    h.keys("Left Left");
    assert_eq!(algorithm(&h).next(), first, "← goes back");
    h.keys("Right Up");
    assert_eq!(algorithm(&h), first);
    // The follow-links checkbox toggles (on and off again).
    h.keys("Down Down Space");
    let prompt = h.state.dialogs.top_as::<DupeOptionsPrompt>().unwrap();
    assert!(prompt.follow_links);
    h.assert_screen(&format!("[x] {}", t("dupes_follow_links")));
    h.keys("Space Up Up");
    h.keys("Enter");
    h.settle();
    assert!(h.state.dialogs.top_as::<DuplicatesView>().is_some());
    assert_eq!(h.state.dupes.file_count(), 3);
    h.assert_screen("c.txt");
    h.assert_no_screen("unique.txt");

    // Mark all but the first copy, then delete them through the usual
    // confirmation.
    h.keys("f Delete");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::ConfirmDelete(_))
    ));
    h.keys("Enter");
    h.wait_until("delete the marked copies", |h| {
        !h.exists("work/left/b.txt") && !h.exists("work/left/c.txt")
    });
    h.settle();
    assert!(h.exists("work/left/a.txt"));
    assert!(h.state.dialogs.top_as::<DuplicatesView>().is_some());
    assert_eq!(h.state.dupes.file_count(), 0);
    h.keys("Esc");
    assert!(h.state.dialogs.is_empty());
}

#[test]
fn duplicate_finder_goes_to_a_file() {
    let mut h = Harness::new();
    h.write("work/left/x/one.bin", "dup");
    h.write("work/left/y/two.bin", "dup");
    h.reread().keys("@find_duplicates Enter");
    h.settle();
    h.keys("Down Enter");
    h.settle();
    assert!(h.state.dialogs.is_empty());
    assert_eq!(h.state.get_active_panel().current_path, h.left().join("y"));
    assert_eq!(h.cursor_name(), "two.bin");
}

/// The file information closes with the key that opened it (`Ctrl+L` in
/// Norton, `K` in Neovim, `i` in yazi), and says so: in the passive panel
/// and, with that setting off, as a window.
#[test]
fn the_info_panel_key_toggles_the_window() {
    use crate::app::state::popup::InfoPanel;
    for (preset, key) in [("norton", "Ctrl+l"), ("neovim", "K"), ("yazi", "i")] {
        let mut h = Harness::builder().keymap(preset).build();
        h.write("work/left/a.txt", "a");
        h.reread().focus("a.txt").keys(key);
        assert!(h.state.panels.info_active, "{preset}");
        let hint = crate::config::localization::t("info_panel_hide_key");
        let (before, _) = hint.split_once("{}").unwrap();
        h.assert_screen(before.trim());
        h.keys(key);
        assert!(!h.state.panels.info_active, "{preset}: {key} hides it");

        let mut h = Harness::builder()
            .keymap(preset)
            .settings(|s| s.info_in_passive_panel = false)
            .build();
        h.write("work/left/a.txt", "a");
        h.reread().focus("a.txt").keys(key);
        let info = h.state.dialogs.top_as::<InfoPanel>().expect("info window");
        let hint = crate::config::localization::t("info_panel_close_key");
        let (before, _) = hint.split_once("{}").unwrap();
        assert!(info.lines.last().unwrap().starts_with(before), "{preset}");
        h.keys(key);
        assert!(h.state.dialogs.is_empty(), "{preset}: {key} closes it");
    }
}

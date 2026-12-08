//! Panel navigation: folders in and out, hidden files, symlinked folders,
//! quick filter.

use crate::test_harness::Harness;

fn sandbox_with_tree(keymap: &str) -> Harness {
    let h = Harness::builder().keymap(keymap).build();
    h.write("work/left/docs/readme.txt", "hello");
    h.write("work/left/docs/inner/deep.txt", "deep");
    h.write("work/left/alpha.txt", "a");
    h.write("work/left/beta.log", "b");
    h.write("work/left/.secret", "s");
    h
}

#[test]
fn enter_and_leave_folders_in_both_keymaps() {
    for keymap in ["norton", "vscode"] {
        let mut h = sandbox_with_tree(keymap);
        h.reread();
        h.assert_screen("docs");
        h.focus("docs").keys("Enter");
        assert_eq!(
            h.state.get_active_panel().current_path,
            h.left().join("docs")
        );
        h.assert_screen("readme.txt");
        h.focus("inner").keys("Enter");
        h.assert_screen("deep.txt");
        // Backspace goes up and lands on the folder we left.
        h.keys("Backspace");
        assert_eq!(h.cursor_name(), "inner", "{keymap}");
        // `..` + Enter goes up too.
        h.focus("..").keys("Enter");
        assert_eq!(h.state.get_active_panel().current_path, h.left());
        assert_eq!(h.cursor_name(), "docs", "{keymap}");
    }
}

#[test]
fn hidden_files_toggle() {
    for keymap in ["norton", "vscode"] {
        let mut h = sandbox_with_tree(keymap);
        h.reread();
        assert!(!h.names().contains(&".secret".to_string()), "{keymap}");
        h.keys("@toggle_hidden");
        assert!(h.ctx.config.settings.show_hidden, "{keymap}");
        assert!(h.names().contains(&".secret".to_string()), "{keymap}");
        h.assert_screen(".secret");
        h.keys("@toggle_hidden");
        assert!(!h.names().contains(&".secret".to_string()), "{keymap}");
    }
}

#[cfg(unix)]
#[test]
fn symlinked_folder_opens_as_a_folder() {
    let mut h = sandbox_with_tree("norton");
    std::os::unix::fs::symlink(h.left().join("docs"), h.left().join("link")).unwrap();
    h.reread();
    h.focus("link").keys("Enter");
    assert_eq!(
        h.state.get_active_panel().current_path,
        h.left().join("link")
    );
    h.assert_screen("readme.txt");
    assert!(h.state.dialogs.is_empty());
}

/// Entries without `..`, in panel order.
fn listed(h: &Harness) -> Vec<String> {
    h.names().into_iter().filter(|n| n != "..").collect()
}

#[test]
fn quick_filter_brings_matches_first_shows_in_the_title_and_esc_clears() {
    for keymap in ["norton", "vscode"] {
        let mut h = sandbox_with_tree(keymap);
        h.reread();
        let before = listed(&h);
        let badge = |text: &str| {
            crate::config::localization::t("panel_quick_filter_badge").replace("{}", text)
        };
        // Matches (substring, any case) move to the top of the list.
        h.keys("@quick_filter").text("BET");
        assert_eq!(listed(&h)[0], "beta.log", "{keymap}");
        h.assert_screen(&badge("BET"));
        h.keys("Esc");
        assert!(h.state.dialogs.is_empty());
        assert_eq!(listed(&h), before, "{keymap}: Esc clears the filter");
        h.assert_no_screen(&badge("BET"));
        // Enter keeps the filter, and the title says so.
        h.keys("@quick_filter").text("alp").keys("Enter");
        assert!(h.state.dialogs.is_empty());
        assert_eq!(listed(&h)[0], "alpha.txt", "{keymap}");
        assert_eq!(
            h.state.get_active_panel().quick_filter_mask.as_deref(),
            Some("alp")
        );
        h.assert_screen(&badge("alp"));
        // Esc in the prompt clears a kept filter too (it used to bring it
        // back).
        h.keys("@quick_filter Esc");
        assert_eq!(h.state.get_active_panel().quick_filter_mask, None);
        assert_eq!(listed(&h), before, "{keymap}");
        h.assert_no_screen(&badge("alp"));
    }
}

#[test]
fn panel_filter_keeps_folders_and_shows_in_the_title() {
    let mut h = sandbox_with_tree("norton");
    h.write("work/left/docs/inner/notes.log", "n");
    h.reread();
    h.keys("@file_panel_filter").text("*.txt").keys("Enter");
    // Files outside the mask go, folders stay so the panel can be walked.
    assert_eq!(listed(&h), ["docs", "alpha.txt"]);
    let badge = crate::config::localization::t("panel_filter_badge").replace("{}", "*.txt");
    h.assert_screen(&badge);
    // The filter belongs to the panel: it follows into other folders and
    // the title keeps saying so.
    h.focus("docs").keys("Enter");
    h.focus("inner").keys("Enter");
    assert_eq!(listed(&h), ["deep.txt"]);
    h.assert_screen(&badge);
    // Reopened, the mask is proposed selected: typing replaces it.
    h.keys("@file_panel_filter").text("*.log").keys("Enter");
    assert_eq!(listed(&h), ["notes.log"]);
    // An empty mask clears it.
    h.keys("@file_panel_filter");
    for _ in 0.."*.txt".len() {
        h.keys("Backspace");
    }
    h.keys("Enter");
    assert_eq!(listed(&h), ["deep.txt", "notes.log"]);
    h.assert_no_screen(&badge);
}

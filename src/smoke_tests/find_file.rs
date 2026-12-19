//! Find file runs as a background job: matches fill the results list and
//! Esc cancels the search.

use crate::app::state::PopupType;
use crate::app::state::popup::SearchResults;
use crate::test_harness::Harness;

fn results(h: &Harness) -> Option<(usize, bool)> {
    match h.state.dialogs.top() {
        Some(PopupType::SearchResults(SearchResults {
            results, searching, ..
        })) => Some((results.len(), *searching)),
        _ => None,
    }
}

#[test]
fn find_file_lists_matches_then_esc_cancels() {
    let mut h = Harness::new();
    h.write("work/left/needle_one.txt", "x");
    h.write("work/left/sub/needle_two.txt", "x");
    h.write("work/left/other.txt", "x");
    h.reread().keys("@find_file");
    h.text("needle").keys("Enter");
    h.wait_until("search finished", |h| results(h) == Some((2, false)));
    assert!(!h.state.search.is_running());

    h.keys("Esc");
    assert!(results(&h).is_none());
}

/// The results are named below the folder searched, show the matching
/// line of a content search, and the title says what was searched.
#[test]
fn results_are_relative_and_show_the_matching_line() {
    let mut h = Harness::builder().size(100, 30).build();
    h.write("work/left/sub/notes.txt", "first\nthe needle line\nlast\n");
    h.write("work/left/other.txt", "nothing here");
    h.reread().keys("@find_file");
    h.keys("Down").text("needle").keys("Enter");
    h.wait_until("search finished", |h| results(h) == Some((1, false)));
    h.assert_screen("files containing \"needle\"");
    let sep = std::path::MAIN_SEPARATOR;
    h.assert_screen(&format!("sub{sep}notes.txt  2: the needle line"));
    h.assert_no_screen("work/left/sub");
}

/// A folder typed in the dialog is searched instead of the panel's; one
/// that does not exist is reported.
#[test]
fn the_folder_searched_can_be_changed() {
    let mut h = Harness::new();
    h.write("work/left/here.txt", "x");
    h.write("work/right/there.txt", "x");
    h.reread().keys("@find_file Up");
    h.keys("Ctrl+A")
        .text("../right")
        .keys("Down")
        .text("t*.txt")
        .keys("Enter");
    h.wait_until("search finished", |h| results(h) == Some((1, false)));
    h.assert_screen("there.txt");

    h.keys("Esc @find_file Up Ctrl+A")
        .text("missing")
        .keys("Down")
        .text("x")
        .keys("Enter");
    h.assert_screen("does not exist");
}

/// F3 views a result and the list is there again afterwards; P lists the
/// results in the panel, named below the folder searched.
#[test]
fn a_result_is_viewed_or_the_results_sent_to_the_panel() {
    let mut h = Harness::new();
    h.write("work/left/a/one.log", "alpha");
    h.write("work/left/b/two.log", "beta");
    h.write("work/left/c.txt", "x");
    h.reread().keys("@find_file").text("*.log").keys("Enter");
    h.wait_until("search finished", |h| results(h) == Some((2, false)));
    h.keys("@view");
    h.wait_until("viewer", |h| {
        matches!(
            h.state.screens.active(),
            crate::app::state::Screen::Viewer(_)
        )
    });
    h.keys("Esc");
    assert!(results(&h).is_some());

    h.keys("p");
    assert!(results(&h).is_none());
    h.wait_until("results in the panel", |h| {
        h.state.get_active_panel().entries.len() == 3
    });
    h.assert_screen("[search results]");
    h.assert_screen(&format!("a{}one.log", std::path::MAIN_SEPARATOR));
    h.assert_no_screen("c.txt");
    // Leaving the folder ends the list.
    h.keys("Home Enter");
    h.wait_until("parent", |h| h.state.get_active_panel().found.is_none());
}

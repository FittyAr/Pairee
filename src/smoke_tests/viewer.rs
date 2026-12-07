//! Internal viewer (F3): legacy encodings, search, hex view, encoding
//! selector and a large file.

use crate::app::state::{PopupType, Screen};
use crate::test_harness::Harness;
use crate::ui::viewer::{ViewerMode, ViewerState};

fn viewer(h: &Harness) -> &ViewerState {
    match Some(h.state.screens.active()) {
        Some(Screen::Viewer(vw)) => vw,
        _ => panic!("viewer screen expected\n{}", h.screen_text()),
    }
}

/// Opens `name` (in the left panel) in the viewer and waits for the index.
fn open(h: &mut Harness, name: &str) {
    h.reread().focus(name).keys("@view");
    h.wait_until("viewer index", |h| viewer(h).doc.index_progress().is_none());
}

#[test]
fn latin1_text_search_hex_and_encoding_selector() {
    for keymap in ["norton", "vscode"] {
        let mut h = Harness::builder().keymap(keymap).build();
        let mut body = b"caf\xe9 se\xf1or\n".to_vec();
        for n in 0..200 {
            body.extend_from_slice(format!("relleno {n}\n").as_bytes());
        }
        body.extend_from_slice(b"aguja final\n");
        h.write("work/left/latin1.txt", &body);
        open(&mut h, "latin1.txt");
        h.assert_screen("café señor");

        // F7 searches from the current line and scrolls to the hit.
        h.keys("F7");
        assert!(matches!(
            h.state.dialogs.top(),
            Some(PopupType::ViewerSearchPrompt(_))
        ));
        h.text("aguja").keys("Enter");
        assert_eq!(viewer(&h).scroll, 201, "{keymap}");
        h.assert_screen("aguja final");
        // Enter closed the dialog: the hit (or "Not found") is in view,
        // and Shift+F3 / F3 go to the previous / next match.
        assert!(h.state.dialogs.top().is_none(), "{keymap}");
        h.keys("Shift+F3");
        assert_eq!(viewer(&h).scroll, 201, "the only match, {keymap}");
        h.keys("F7").text("no existe").keys("Enter");
        h.assert_screen("Not found: no existe");

        // F4 toggles the hex dump and back.
        h.keys("Home F4");
        assert_eq!(viewer(&h).mode, ViewerMode::Hex);
        h.assert_screen("63 61 66 E9");
        h.keys("F4");
        assert_eq!(viewer(&h).mode, ViewerMode::Text);

        // F8: pick UTF-8 explicitly; é is no longer valid.
        h.keys("F8");
        assert!(matches!(
            h.state.dialogs.top(),
            Some(PopupType::ViewerEncoding(_))
        ));
        h.keys("Home Enter");
        assert_eq!(viewer(&h).doc.encoding(), encoding_rs::UTF_8);
        h.wait_until("reindex", |h| viewer(h).doc.index_progress().is_none());
        h.assert_screen("caf\u{FFFD}");
        h.keys("Esc");
        assert!(matches!(
            Some(h.state.screens.active()),
            Some(Screen::Panels)
        ));
    }
}

#[test]
fn large_sparse_file_opens_and_scrolls() {
    let mut h = Harness::new();
    let path = h.write("work/left/big.bin", b"head\n");
    let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    // Sparse (or lazily zero-filled) on the usual filesystems: cheap.
    file.set_len(300 * 1024 * 1024).unwrap();
    drop(file);
    h.reread().focus("big.bin").keys("@view");
    assert!(!viewer(&h).loading);
    h.render();
    h.keys("PageDown End F4 End Home F4");
    h.render();
    h.keys("Esc");
    assert!(matches!(
        Some(h.state.screens.active()),
        Some(Screen::Panels)
    ));
}

#[test]
fn key_bar_shows_the_encoding_key() {
    let mut h = Harness::new();
    h.write("work/left/a.txt", "text");
    open(&mut h, "a.txt");
    h.assert_screen(&crate::config::localization::t("fkey_vw_encoding"));
    h.keys("F8");
    assert!(
        h.state.dialogs.top().is_some(),
        "F8 opens the encoding selector"
    );
}

/// QB-03: Enter and F3 on a broken link say it is broken in an error box
/// instead of opening the viewer with the read error as its only line.
#[cfg(unix)]
#[test]
fn a_broken_link_is_refused_with_an_error_instead_of_viewed() {
    let mut h = Harness::new();
    h.write("work/left/kept.txt", "x");
    let left = h.left();
    std::os::unix::fs::symlink(left.join("missing"), left.join("dangling")).unwrap();
    for keys in ["Enter", "@view"] {
        h.reread().focus("dangling").keys(keys);
        assert!(
            !matches!(h.state.screens.active(), Screen::Viewer(_)),
            "{keys}: no viewer\n{}",
            h.screen_text()
        );
        let message =
            crate::config::localization::t("fs_error_broken_link").replacen("{}", "dangling", 1);
        match h.state.dialogs.top() {
            Some(PopupType::Error(error)) => assert_eq!(error.0, message, "{keys}"),
            other => panic!("{keys}: error box expected, got {other:?}"),
        }
        h.keys("Esc");
    }
}

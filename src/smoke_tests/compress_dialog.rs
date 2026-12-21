//! The Compress dialog (Shift+F1): format, level and password reach the
//! archive, and the password is never shown.

use crate::fs::archive::browsable_reader;
use crate::test_harness::Harness;

#[test]
fn the_chosen_format_and_password_reach_the_archive() {
    let mut h = Harness::new();
    h.write("work/left/docs/a.txt", "alpha");
    h.reread().focus("docs").keys("@compress_files");
    h.assert_screen("Format: < .zip >");
    h.assert_screen("Level: < Normal >");
    // ← on the format row goes back to the last format, 7z.
    h.keys("Down Left Down Right Down").text("pw");
    h.assert_screen("Format: < .7z >");
    h.assert_screen("Level: < Maximum >");
    h.assert_screen("Password: **");
    assert!(!h.screen_text().contains("pw"), "the password is masked");
    h.keys("Enter").wait_for_transfers();
    let archive = h.right().join("docs.7z");
    let bytes = std::fs::read(&archive).expect("the 7z was written");
    assert!(!bytes.windows(5).any(|w| w == b"alpha"), "encrypted");
}

#[test]
fn a_typed_extension_shows_as_the_format() {
    let mut h = Harness::new();
    h.write("work/left/notes.md", "# notes");
    h.reread().focus("notes.md").keys("@compress_files");
    h.keys("End").text(".7z");
    h.assert_screen("Format: < .7z >");
}

#[test]
fn tar_formats_take_no_password_and_are_readable() {
    let mut h = Harness::new();
    h.write("work/left/notes.md", "# notes");
    h.reread().focus("notes.md").keys("@compress_files");
    h.keys("Down Right Right");
    h.assert_screen("Format: < .tar.zst >");
    h.assert_screen("Password: only for .zip and .7z");
    // A password typed anyway is refused, never dropped; once cleared the
    // archive is made.
    h.keys("Down Down").text("pw").keys("Enter");
    h.assert_screen("A password needs a .zip or .7z archive");
    h.keys("Esc Backspace Backspace Enter").wait_for_transfers();
    let archive = h.right().join("notes.tar.zst");
    let entries = browsable_reader(&archive)
        .unwrap()
        .entries(&archive)
        .unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "notes.md");
}

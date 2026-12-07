//! Panel colors: the user's "Files highlighting" rules and theme changes
//! reach the rendered rows.

use crate::ui::highlight::HighlightRule;
use ratatui::style::Color;

use crate::test_harness::Harness;

#[test]
fn panel_uses_the_users_highlight_rules() {
    let mut h = Harness::builder()
        .settings(|s| {
            s.highlight_rules = vec![HighlightRule::new("*.xyz", "Magenta")];
        })
        .build();
    h.write("work/left/data.xyz", "x");
    h.write("work/left/main.rs", "x");
    h.reread().focus("..");
    let (col, row) = h.locate("data.xyz");
    assert_eq!(h.cell_style(col, row).fg, Some(Color::Magenta));
    // The built-in rule for sources is gone: the user replaced the list.
    let (col, row) = h.locate("main.rs");
    assert_ne!(h.cell_style(col, row).fg, Some(Color::LightGreen));

    // Edited rules apply on the next frame.
    h.ctx.config.settings.highlight_rules = vec![HighlightRule::new("*.rs", "LightRed")];
    assert_eq!(h.cell_style(col, row).fg, Some(Color::LightRed));
}

#[test]
fn theme_changes_reach_the_next_frame() {
    let mut h = Harness::new();
    h.write("work/left/a.txt", "x");
    h.reread().focus("a.txt");
    let (col, row) = h.locate("a.txt");
    assert_eq!(h.cell_style(col, row).bg, Some(Color::Blue));
    h.ctx.config.theme = crate::config::theme::Theme::classic_blue();
    assert_eq!(h.cell_style(col, row).bg, Some(Color::Rgb(0, 0xAA, 0xAA)));
}

/// The status and totals lines under a panel take the panel background
/// across their whole width, not only behind their text (visible with
/// `classic_blue`, whose panels are not the terminal background).
#[test]
fn panel_footer_rows_are_filled_with_the_panel_colors() {
    let mut h = Harness::new();
    h.write("work/left/a.txt", "x");
    h.ctx.config.theme = crate::config::theme::Theme::classic_blue();
    h.reread();
    let tagged = crate::config::localization::t("label_tagged");
    let (_, status_row) = h.locate(&tagged);
    let blue = Some(Color::Rgb(0, 0, 0xAA));
    for row in [status_row, status_row + 1] {
        // Past the end of the text, near the right edge of the left panel.
        assert_eq!(h.cell_style(45, row).bg, blue, "row {row}");
    }
}

/// Links show what they are before their name (`~` to a folder, `@` to a
/// file, `!` broken, which is also red), and `.tgz` is colored as an
/// archive like `.zip`.
#[cfg(unix)]
#[test]
fn links_are_marked_and_tarballs_colored_as_archives() {
    use std::os::unix::fs::symlink;
    let mut h = Harness::new();
    h.write("work/left/target.txt", "x");
    h.mkdir("work/left/dir");
    h.write("work/left/left.tgz", "x");
    h.write("work/left/b.zip", "x");
    let left = h.left();
    symlink(left.join("target.txt"), left.join("to_file")).unwrap();
    symlink(left.join("dir"), left.join("to_dir")).unwrap();
    symlink(left.join("missing"), left.join("dangling")).unwrap();
    h.reread().focus("..");
    h.assert_screen("@to_file");
    h.assert_screen("~to_dir");
    h.assert_screen("!dangling");
    let (col, row) = h.locate("!dangling");
    assert_eq!(h.cell_style(col, row).fg, Some(h.ctx.theme().ui.danger));
    let (col, row) = h.locate("left.tgz");
    let tgz = h.cell_style(col, row).fg;
    let (col, row) = h.locate("b.zip");
    assert_eq!(tgz, h.cell_style(col, row).fg);
    assert_eq!(tgz, Some(Color::LightRed));
}

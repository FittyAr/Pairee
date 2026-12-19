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
    assert_ne!(
        h.cell_style(col, row).fg,
        Some(Color::Rgb(0x7E, 0xE7, 0x87))
    );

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
    assert_eq!(
        h.cell_style(col, row).bg,
        Some(Color::Rgb(0x1A, 0xA4, 0xD7))
    );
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
    assert_eq!(tgz, Some(Color::Rgb(0xFF, 0x7B, 0x72)));
}

/// With the menu bar hidden, the clock sits over the top-right corner of
/// the panels and the right panel's title makes room for it; turned off,
/// or with the menu bar always shown, it is not drawn there.
#[test]
fn the_clock_shows_in_the_corner_while_the_menu_bar_is_hidden() {
    let mut h = Harness::builder()
        .settings(|s| {
            s.interface_clock = true;
            s.interface_always_show_menu_bar = false;
        })
        .build();
    h.reread();
    let first_row = |h: &mut Harness| h.render().screen_text().lines().next().unwrap().to_string();
    let row = first_row(&mut h);
    let time = crate::ui::clock::text();
    assert!(
        row.ends_with(time.trim_end()) || row.ends_with(&time),
        "{row:?}"
    );
    let mode = format!("[{}", crate::config::localization::t("panel_mode_full"));
    assert_eq!(
        row.matches(&mode).count(),
        2,
        "both titles keep the view mode: {row:?}"
    );

    h.ctx.config.settings.interface_clock = false;
    let row = first_row(&mut h);
    assert!(!row.contains(time.trim()), "{row:?}");

    h.ctx.config.settings.interface_clock = true;
    h.ctx.config.settings.interface_always_show_menu_bar = true;
    let row = first_row(&mut h);
    assert!(!row.contains('┐'), "the menu bar is the top row: {row:?}");
}

/// A tagged file has the tag color on its own background, in bold, so it
/// never looks like a file type of a similar color; the cursor over it is
/// a bar of the tag color.
#[test]
fn tagged_files_stand_apart_from_the_type_colors() {
    use ratatui::style::Modifier;
    let mut h = Harness::builder()
        .settings(|s| s.highlight_rules = vec![HighlightRule::new("*.png", "Yellow")])
        .build();
    h.write("work/left/a.png", "x");
    h.write("work/left/b.png", "x");
    h.reread().focus("a.png");
    h.keys("Insert");
    let theme = h.ctx.theme();
    let (col, row) = h.locate("a.png");
    let tagged = h.cell_style(col, row);
    assert_eq!(
        (tagged.fg, tagged.bg),
        (Some(theme.marked_fg), Some(theme.marked_bg))
    );
    assert!(tagged.add_modifier.contains(Modifier::BOLD));
    let (col, row) = h.locate("b.png");
    let cursor_row = row;
    assert_eq!(h.cell_style(col, row).bg, Some(theme.selection_bg));
    h.keys("Up");
    let (col, row) = h.locate("a.png");
    assert_ne!(row, cursor_row);
    let under_cursor = h.cell_style(col, row);
    assert_eq!(under_cursor.bg, Some(theme.marked_fg));
    assert_eq!(under_cursor.fg, Some(theme.selection_fg));
}

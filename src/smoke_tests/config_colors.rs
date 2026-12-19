//! The color dialogs of the configuration dialog open over it, and what
//! they save reaches its draft (so OK does not undo it).

use crate::app::state::ConfigurationDialogState;
use crate::app::state::popup::{ColorGroupsDialog, FilesHighlightingDialog};
use crate::test_harness::Harness;

#[test]
fn color_dialogs_open_over_the_configuration_and_update_its_draft() {
    let mut h = Harness::new();
    let config = ConfigurationDialogState::new(&h.ctx.config, 0, 0, false);
    h.state.dialogs.replace(config);
    h.state.dialogs.push(ColorGroupsDialog {
        cursor_idx: 0,
        edit: None,
        theme: Box::new(h.ctx.config.theme.clone()),
    });
    // `s` saves the colors: the theme becomes custom, in the draft too.
    h.keys("s");
    let dialog = h.state.dialogs.top_as::<ConfigurationDialogState>();
    let dialog = dialog.expect("back to the configuration dialog");
    assert_eq!(dialog.draft.theme, "custom");
    assert_eq!(h.ctx.config.settings.theme, "custom");

    let mut rules = h.ctx.config.settings.highlight_rules.clone();
    rules.push(crate::ui::highlight::HighlightRule {
        mask: "*.zz".into(),
        color: "Red".into(),
    });
    h.state.dialogs.push(FilesHighlightingDialog {
        cursor_idx: 0,
        edit: None,
        rules: rules.clone(),
    });
    h.keys("s");
    let dialog = h.state.dialogs.top_as::<ConfigurationDialogState>();
    assert_eq!(dialog.expect("configuration").draft.highlight_rules, rules);
    // Esc in a color dialog goes back without closing the configuration.
    h.state.dialogs.push(FilesHighlightingDialog {
        cursor_idx: 0,
        edit: None,
        rules,
    });
    h.keys("Esc");
    assert!(
        h.state
            .dialogs
            .top_as::<ConfigurationDialogState>()
            .is_some()
    );
}

#[test]
fn left_and_right_change_a_selector_and_keep_the_focus_on_the_rows() {
    use crate::config::settings::MouseMode;
    let mut h = Harness::new();
    // Interface tab, Mouse row (after its title and the clock box).
    let config = ConfigurationDialogState::new(&h.ctx.config, 2, 2, false);
    h.state.dialogs.replace(config);
    let dialog = |h: &Harness| {
        h.state
            .dialogs
            .top_as::<ConfigurationDialogState>()
            .expect("configuration")
            .clone()
    };
    assert_eq!(dialog(&h).draft.mouse, MouseMode::Auto);
    h.keys("Right");
    assert_eq!(dialog(&h).draft.mouse, MouseMode::On);
    h.keys("Left Left");
    assert_eq!(
        dialog(&h).draft.mouse,
        MouseMode::Off,
        "← goes back and wraps"
    );
    assert!(!dialog(&h).focus_on_tabs);
    // On a box ← still moves to the tabs.
    h.keys("Up Left");
    assert!(dialog(&h).focus_on_tabs);
}

/// Cycling the theme previews it at once; Esc brings the chosen one back
/// and F9 keeps the previewed one.
#[test]
fn the_theme_is_previewed_while_choosing_it() {
    use crate::config::theme::Theme;
    let mut h = Harness::new();
    assert_eq!(h.ctx.config.settings.theme, "slate");
    let colors_tab = 6;
    let open = |h: &mut Harness| {
        let config = ConfigurationDialogState::new(&h.ctx.config, colors_tab, 1, false);
        h.state.dialogs.replace(config);
    };
    open(&mut h);
    h.keys("Right");
    assert_eq!(h.ctx.config.theme, Theme::classic_blue(), "previewed");
    assert_eq!(h.ctx.config.settings.theme, "slate", "not chosen yet");
    h.keys("Esc");
    assert_eq!(h.ctx.config.theme, Theme::default(), "back to slate");

    open(&mut h);
    h.keys("Right F9");
    assert_eq!(h.ctx.config.settings.theme, "classic_blue");
    assert_eq!(h.ctx.config.theme, Theme::classic_blue());
}

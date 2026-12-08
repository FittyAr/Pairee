//! Notifications (a plugin's `pairee.app.notify`, the Plugin Manager's
//! install and update notices) go over the open dialogs: closing one gives
//! back the dialog under it as it was, typed text and plugin widget
//! included.

use crate::app::state::PopupType;
use crate::app::state::popup::{MkDirPrompt, PluginMenuState, PluginPreview, Renderable};
use crate::plugin::manager::{PluginRequest, apply_request};
use crate::test_harness::Harness;

/// What a plugin's `pairee.app.notify(title, msg, level)` (and every
/// Plugin Manager notice) delivers.
fn notify(h: &mut Harness, title: &str, msg: &str, level: &str) {
    let request = PluginRequest::Notify {
        title: title.into(),
        msg: msg.into(),
        level: level.into(),
    };
    apply_request(&mut h.state, &h.ctx, request);
}

#[test]
fn a_notification_keeps_a_half_typed_create_folder_dialog() {
    let mut h = Harness::new();
    h.keys("@mkdir").text("carpeta-a-medio");
    notify(&mut h, "QA late", "notice after 4 s", "warn");
    assert!(matches!(h.state.dialogs.top(), Some(PopupType::Warning(_))));
    h.render().assert_screen("notice after 4 s");

    h.keys("Esc");
    let prompt = h
        .state
        .dialogs
        .top_as::<MkDirPrompt>()
        .expect("F7 is still open");
    assert_eq!(prompt.input.text(), "carpeta-a-medio");
    h.render().assert_screen("carpeta-a-medio");
    // It still takes the keys: the name goes on where it was left.
    h.text("-2");
    let prompt = h.state.dialogs.top_as::<MkDirPrompt>().unwrap();
    assert_eq!(prompt.input.text(), "carpeta-a-medio-2");
}

#[test]
fn install_and_update_notices_keep_the_plugin_manager_open() {
    let mut h = Harness::new();
    h.state.dialogs.replace(PluginMenuState {
        cursor_idx: 0,
        ..Default::default()
    });
    notify(&mut h, "Plugin Installed", "Installed 'demo'.", "info");
    notify(
        &mut h,
        "Plugin Update Failed",
        "Failed to update 'demo'",
        "error",
    );
    assert_eq!(
        h.state.dialogs.depth(),
        2,
        "the newer notice replaced the older"
    );
    assert!(matches!(h.state.dialogs.top(), Some(PopupType::Error(_))));
    h.keys("Esc");
    assert!(h.state.dialogs.top_as::<PluginMenuState>().is_some());
}

#[test]
fn a_notification_keeps_the_plugin_widget_of_the_quick_view() {
    use crate::app::state::popup::plugin_widget::{WList, WText};
    let mut h = Harness::new();
    h.write("work/left/a.txt", "plain text");
    h.reread().focus("a.txt").keys("@quick_view");
    let path = h.left().join("a.txt");
    let widget = |text: &str| {
        Box::new(PluginPreview {
            widget: Renderable::List(WList {
                items: vec![WText::raw(text)],
                block: None,
                style: Default::default(),
            }),
            plugin: "demo".into(),
            skip: 0,
            seekable: false,
        })
    };
    // The report, then the notice that it is ready (in that order, as the
    // disk-usage plugin sends them), and a widget that arrives while the
    // notice is up.
    apply_request(
        &mut h.state,
        &h.ctx,
        PluginRequest::UpdatePluginWidget {
            path: path.clone(),
            preview: widget("REPORT-ONE"),
        },
    );
    notify(&mut h, "demo", "report ready", "info");
    assert!(matches!(h.state.dialogs.top(), Some(PopupType::Info(_))));
    // The quick view stays drawn in its panel behind the notice (it showed
    // the file list there).
    h.render().assert_screen("REPORT-ONE");
    h.assert_screen("report ready");
    apply_request(
        &mut h.state,
        &h.ctx,
        PluginRequest::UpdatePluginWidget {
            path,
            preview: widget("REPORT-TWO"),
        },
    );

    h.keys("Esc");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::QuickViewPanel(qv)) if qv.plugin.is_some()
    ));
    h.render().assert_screen("REPORT-TWO");
}

/// A plugin's Lua error shows in an error box naming the plugin, over what
/// is open, instead of only in `app.log`.
#[test]
fn a_plugin_failure_shows_in_an_error_box() {
    let mut h = Harness::new();
    h.keys("@mkdir");
    let request = PluginRequest::PluginFailed {
        plugin: "qahola".into(),
        message: "qahola/main.lua:27: attempt to call a nil value".into(),
    };
    apply_request(&mut h.state, &h.ctx, request);
    assert!(matches!(h.state.dialogs.top(), Some(PopupType::Error(_))));
    h.render()
        .assert_screen("Plugin 'qahola' failed: qahola/main.lua:27:");
    h.keys("Esc");
    assert!(h.state.dialogs.top_as::<MkDirPrompt>().is_some());
}

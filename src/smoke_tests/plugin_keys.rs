//! Plugin commands live in the keymap: their suggested keys bind when free,
//! they show in the palette, and the actions plugins emit run.

use crate::app::actions::command_palette::all_palette_items;
use crate::keybindings::{Action, plugin_commands};
use crate::plugin::loader::PluginManifest;
use crate::terminal::Event;
use crate::test_harness::Harness;
use std::path::PathBuf;

/// Registers the commands of `tests/plugin_acceptance/keymap_command`.
fn register_acceptance_plugin() -> plugin_commands::PluginCommandId {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/plugin_acceptance/keymap_command");
    let manifest = PluginManifest::read_from_dir(&dir).expect("manifest");
    plugin_commands::register(&manifest.name, manifest.keymap_commands());
    plugin_commands::find("plugin.acceptance-keymap.hop").expect("hop registered")
}

#[test]
fn loaded_plugin_commands_join_the_keymap_and_the_palette() {
    let mut h = Harness::new();
    let hop = register_acceptance_plugin();
    // Any event lets the loop pick up the change and rebuild the keymap.
    h.send(Event::Tick);
    assert_eq!(
        h.ctx.resolver.key_for_action(Action::Plugin(hop)),
        Some("Alt+H")
    );
    assert!(
        all_palette_items()
            .iter()
            .any(|(label, action)| *action == Action::Plugin(hop) && label.contains("Hop"))
    );
    let rows = &h.ctx.resolver.load_report().conflicts;
    assert!(rows.is_empty(), "{rows:?}");
}

#[test]
fn emitted_actions_run_like_key_presses() {
    let mut h = Harness::new();
    h.state
        .plugins
        .emitted_actions
        .push(Action::FocusRightPanel);
    h.send(Event::Tick);
    assert_eq!(h.state.panels.active, crate::app::state::ActivePanel::Right);
    assert!(h.state.plugins.emitted_actions.is_empty());
}

/// Uninstalling from the Plugin Manager asks first; Esc keeps the plugin
/// and Enter removes it, leaving the manager open with the rows refreshed.
#[test]
fn plugin_uninstall_asks_first() {
    use crate::app::state::PopupType;
    use crate::app::state::popup::{ConfirmUninstallPlugin, PluginMenuState};
    use crate::plugin::updater::types::PinnedPlugin;
    use crate::plugin::updater::{read_lockfile, write_lockfile};
    let mut h = Harness::new();
    let mut lock = read_lockfile();
    lock.plugins.insert(
        "demo".into(),
        PinnedPlugin {
            version: "1.0.0".into(),
            pinned: false,
            files: Default::default(),
            local: false,
        },
    );
    write_lockfile(&lock).expect("lockfile");
    let dir = crate::config::paths::get_installed_plugin_dir("demo");
    std::fs::create_dir_all(&dir).expect("plugin dir");
    let installed = crate::app::input_popup::plugin_menu::reload_installed_plugins(&h.ctx, None);
    assert_eq!(installed.len(), 1);
    h.state.dialogs.replace(PluginMenuState {
        installed,
        ..Default::default()
    });

    h.keys("d");
    let asked = h.state.dialogs.top_as::<ConfirmUninstallPlugin>();
    assert_eq!(asked.map(|q| q.name.as_str()), Some("demo"));
    h.assert_screen("'demo'");
    h.keys("Esc");
    assert!(read_lockfile().plugins.contains_key("demo"), "Esc keeps it");
    assert!(dir.exists());

    h.keys("Delete Enter");
    assert!(!read_lockfile().plugins.contains_key("demo"));
    assert!(!dir.exists());
    match h.state.dialogs.top() {
        Some(PopupType::PluginMenu(menu)) => assert!(menu.installed.is_empty()),
        other => panic!("the manager stays open: {other:?}"),
    }
    assert_eq!(h.state.dialogs.depth(), 1);
}

/// `pairee.app.notify(title, msg, level)` shows Pairee's own error and
/// warning boxes for `"error"` and `"warn"`, not the information box.
#[test]
fn plugin_notifications_honour_their_level() {
    use crate::plugin::manager::{PluginRequest, apply_request};
    let mut h = Harness::new();
    for (level, title) in [
        ("error", " Error Dialog "),
        ("warn", " Warning "),
        ("info", " Information "),
    ] {
        apply_request(
            &mut h.state,
            &h.ctx,
            PluginRequest::Notify {
                title: "Demo".into(),
                msg: format!("{level} text"),
                level: level.into(),
            },
        );
        h.assert_screen(title);
        h.assert_screen(&format!("Demo: {level} text"));
    }
}

/// A plugin copied into the plugins folder by hand shows in the Plugin
/// Manager marked `[M]`, untrusted; it can be trusted and uninstalled, and
/// pin / update explain why they do not apply to it.
#[test]
fn plugins_copied_by_hand_show_in_the_manager() {
    use crate::app::state::popup::{InfoMessage, PluginMenuState};
    let mut h = Harness::new();
    let dir = crate::config::paths::get_installed_plugin_dir("by-hand");
    std::fs::create_dir_all(&dir).expect("plugin dir");
    std::fs::write(
        dir.join("manifest.toml"),
        "name = \"by-hand\"\nversion = \"0.3.0\"\n",
    )
    .expect("manifest");
    let installed = crate::app::input_popup::plugin_menu::reload_installed_plugins(&h.ctx, None);
    h.state.dialogs.replace(PluginMenuState {
        installed,
        ..Default::default()
    });
    h.assert_screen("by-hand v0.3.0 [M] [U]");
    h.assert_screen("Copied into the plugins folder by hand");

    h.keys("t");
    assert!(h.ctx.config.settings.plugins["by-hand"].trusted);
    h.assert_screen("by-hand v0.3.0 [M] [T]");

    h.keys("p");
    let shown = h.state.dialogs.top_as::<InfoMessage>().map(|m| m.0.clone());
    assert!(shown.is_some_and(|m| m.contains("by hand")));
    h.keys("Esc");

    h.keys("d Enter");
    assert!(!dir.exists());
    let menu = h.state.dialogs.top_as::<PluginMenuState>().expect("open");
    assert!(menu.installed.is_empty());
    assert!(!h.ctx.config.settings.plugins.contains_key("by-hand"));
}

/// Opening the Plugin Manager lists the installed plugins from local data
/// without asking the registry; the Search tab (or `r`) loads the index,
/// from a recent fetch when there is one, which adds the update badges.
#[test]
fn the_plugin_manager_opens_from_local_data_and_loads_the_registry_lazily() {
    use crate::app::state::popup::{IndexLoad, PluginMenuState};
    use crate::plugin::manager::{PluginRequest, apply_request};
    use crate::plugin::updater::registry::parse_index;
    use crate::plugin::updater::types::PinnedPlugin;
    use crate::plugin::updater::{read_lockfile, write_lockfile};
    let mut h = Harness::new();
    h.ctx.config.settings.plugins_enabled = true;
    let mut lock = read_lockfile();
    lock.plugins.insert(
        "demo".into(),
        PinnedPlugin {
            version: "1.0.0".into(),
            pinned: false,
            files: Default::default(),
            local: false,
        },
    );
    write_lockfile(&lock).expect("lockfile");
    let index = parse_index(
        "[plugins.demo]\nname = \"demo\"\nversion = \"1.1.0\"\n\
         [plugins.other]\nname = \"other\"\nversion = \"2.0.0\"\n",
    )
    .expect("index");
    let menu = |h: &Harness| {
        h.state
            .dialogs
            .top_as::<PluginMenuState>()
            .expect("open")
            .clone()
    };

    h.keys("@plugin_menu");
    assert_eq!(
        menu(&h).index_load,
        IndexLoad::NotLoaded,
        "no fetch on open"
    );
    h.assert_screen("demo v1.0.0 [U]");
    h.assert_screen("Not checked");

    // No index fetched yet, and the harness cannot fetch one: the Search
    // tab says so; when an index arrives, it lists it and badges updates.
    h.keys("Tab");
    assert!(matches!(menu(&h).index_load, IndexLoad::Failed(_)));
    h.assert_screen("Could not load the plugin registry");
    apply_request(
        &mut h.state,
        &h.ctx,
        PluginRequest::RegistryIndexLoaded {
            index: Ok(index.clone()),
        },
    );
    assert_eq!(menu(&h).registry.len(), 2);
    h.assert_screen("2.0.0");
    assert_eq!(
        menu(&h).installed[0].update_available.as_deref(),
        Some("1.1.0")
    );

    // A recently fetched index is used at once when the manager opens.
    let trust = crate::plugin::updater::RegistryTrust::from_settings(&h.ctx.config.settings);
    crate::plugin::updater::registry::remember_index(&trust, &index);
    h.keys("Esc Esc @plugin_menu");
    assert_eq!(menu(&h).index_load, IndexLoad::Loaded);
    h.assert_screen("demo v1.0.0 [U] [▲]");
    h.keys("Tab");
    assert_eq!(
        menu(&h).registry.len(),
        2,
        "Search lists it without a fetch"
    );
}

/// Trust follows the code: a registry plugin whose folder was replaced by
/// hand shows as copied by hand with its trust reset (and the user is told
/// why) when the Plugin Manager opens, and a trust reset reported by an
/// install reaches the running settings and the manager's rows.
#[test]
fn trust_is_reset_when_a_plugins_source_changes() {
    use crate::app::state::popup::{PluginMenuState, WarningMessage};
    use crate::plugin::manager::toggles::{PluginToggle, flip};
    use crate::plugin::manager::{PluginRequest, apply_request};
    use crate::plugin::updater::types::PinnedPlugin;
    use crate::plugin::updater::{read_lockfile, write_lockfile};
    let mut h = Harness::new();
    h.ctx.config.settings.plugins_enabled = true;
    let dir = crate::config::paths::get_installed_plugin_dir("swapped");
    std::fs::create_dir_all(&dir).expect("plugin dir");
    std::fs::write(dir.join("main.lua"), "return {}").expect("main.lua");
    let hash = crate::update::downloader::compute_sha256(&dir.join("main.lua")).expect("hash");
    let mut lock = read_lockfile();
    lock.plugins.insert(
        "swapped".into(),
        PinnedPlugin {
            version: "1.0.0".into(),
            pinned: false,
            files: [("main.lua".to_string(), hash)].into(),
            local: false,
        },
    );
    write_lockfile(&lock).expect("lockfile");
    flip(&mut h.ctx.config, "swapped", PluginToggle::Trust);
    flip(&mut h.ctx.config, "other", PluginToggle::Trust);

    // Untouched: opening the manager keeps everything.
    h.keys("@plugin_menu");
    assert!(h.state.dialogs.top_as::<PluginMenuState>().is_some());
    h.assert_screen("swapped v1.0.0 [T]");

    // Replaced by hand.
    std::fs::write(dir.join("main.lua"), "-- other code\nreturn {}").expect("main.lua");
    h.keys("Esc @plugin_menu");
    let warning = h
        .state
        .dialogs
        .top_as::<WarningMessage>()
        .map(|w| w.0.clone());
    assert!(warning.is_some_and(|w| w.contains("'swapped'")));
    assert!(!h.ctx.config.settings.plugins["swapped"].trusted);
    assert!(!read_lockfile().plugins.contains_key("swapped"));
    h.keys("Esc");
    h.assert_screen("swapped v? [M] [U]");

    // An install reported a reset (it already saved it): the running
    // settings and the open manager follow.
    apply_request(
        &mut h.state,
        &h.ctx,
        PluginRequest::TrustReset {
            names: vec!["other".into()],
        },
    );
    h.send(Event::Tick);
    assert!(!h.ctx.config.settings.plugins["other"].trusted);
}

/// The Plugin Manager's key help wraps between its entries: on a
/// 150-column terminal the last keys (Update, Uninstall, Close) used to be
/// cut off at the border.
#[test]
fn plugin_manager_key_help_shows_every_key() {
    use crate::app::state::popup::PluginMenuState;
    for width in [150, 100] {
        let mut h = Harness::builder().size(width, 40).build();
        h.state.dialogs.replace(PluginMenuState::default());
        h.render();
        for key in [
            "[Tab] Switch Tab",
            "[p] Toggle Pin",
            "[u] Update Selected",
            "[U] Update All",
            "[Del/d] Uninstall",
            "[Esc] Close",
        ] {
            h.assert_screen(key);
        }
    }
}

/// `u` on a pinned plugin says to unpin it with `p` (the updater's own
/// error names a CLI command), over the manager, without starting an update.
#[test]
fn updating_a_pinned_plugin_points_to_the_pin_key() {
    use crate::app::state::PopupType;
    use crate::app::state::popup::{InfoMessage, PluginMenuState};
    use crate::plugin::updater::types::PinnedPlugin;
    use crate::plugin::updater::{read_lockfile, write_lockfile};
    let mut h = Harness::new();
    let mut lock = read_lockfile();
    lock.plugins.insert(
        "demo".into(),
        PinnedPlugin {
            version: "1.0.0".into(),
            pinned: true,
            files: Default::default(),
            local: false,
        },
    );
    write_lockfile(&lock).expect("lockfile");
    std::fs::create_dir_all(crate::config::paths::get_installed_plugin_dir("demo")).unwrap();
    let installed = crate::app::input_popup::plugin_menu::reload_installed_plugins(&h.ctx, None);
    h.state.dialogs.replace(PluginMenuState {
        installed,
        ..Default::default()
    });

    h.keys("u");
    match h.state.dialogs.top() {
        Some(PopupType::Info(InfoMessage(text))) => {
            assert!(
                text.contains("'demo'") && text.contains("Press p"),
                "{text}"
            );
            assert!(!text.contains("pairee plugin"), "{text}");
        }
        other => panic!("expected the pin hint, got {other:?}"),
    }
    // `u` once unpinned would start the update (from the network): only
    // check that `p` gets there.
    h.keys("Esc p");
    assert!(!read_lockfile().plugins["demo"].pinned, "p unpinned it");
    let menu = h
        .state
        .dialogs
        .top_as::<PluginMenuState>()
        .expect("manager");
    assert!(!menu.installed[0].pinned);
}

/// The GitHub token of the submit wizard is shown as `*`, like a password,
/// and Esc does not keep it.
#[test]
fn the_submit_token_is_masked_and_not_kept() {
    use crate::app::state::popup::PluginMenuState;
    let mut h = Harness::builder().size(150, 40).build();
    h.ctx.config.settings.plugins_developer_mode = true;
    h.state.dialogs.replace(PluginMenuState {
        active_tab: 2,
        editing_query: true,
        dev_wizard_step: 6,
        dev_wizard_data: vec!["/tmp/demo".into(), "Add demo".into()],
        ..Default::default()
    });
    h.text("ghp_secret42");
    h.render();
    h.assert_no_screen("ghp_secret42");
    h.assert_screen("************|");

    h.keys("Esc");
    let menu = h
        .state
        .dialogs
        .top_as::<PluginMenuState>()
        .expect("manager");
    assert!(menu.search_query.is_empty(), "the token is dropped");
    assert!(menu.dev_wizard_data.is_empty());
}

/// Esc out of the Search typing mode keeps the plugin that was selected, so
/// `i` afterwards installs that one and not the first row.
#[test]
fn leaving_search_typing_keeps_the_selected_plugin() {
    use crate::app::state::popup::PluginMenuState;
    let entry = |name: &str| {
        (
            name.to_string(),
            "1.0.0".into(),
            String::new(),
            String::new(),
        )
    };
    let all = vec![
        entry("archive-inspect"),
        entry("disk-usage"),
        entry("hash-check"),
    ];
    let mut h = Harness::new();
    h.state.dialogs.replace(PluginMenuState {
        active_tab: 1,
        editing_query: true,
        registry: all.clone(),
        all_registry: all,
        ..Default::default()
    });

    h.keys("Down Esc");
    let menu = h
        .state
        .dialogs
        .top_as::<PluginMenuState>()
        .expect("manager");
    assert!(!menu.editing_query);
    assert_eq!(menu.registry[menu.cursor_idx].0, "disk-usage");

    // Filtered, then Esc: the full list, still on the plugin found.
    h.keys("/");
    h.text("hash");
    h.keys("Esc");
    let menu = h
        .state
        .dialogs
        .top_as::<PluginMenuState>()
        .expect("manager");
    assert_eq!(menu.registry.len(), 3);
    assert_eq!(menu.registry[menu.cursor_idx].0, "hash-check");
}

/// A plugin installed from Search shows in Installed while the manager
/// stays open: the finished job makes the manager read its rows again, also
/// under the notification that reports it, and so does going back to the
/// Installed tab.
#[test]
fn installed_plugins_refresh_after_an_install() {
    use crate::app::state::popup::{InfoMessage, PluginMenuState};
    use crate::plugin::manager::{PluginRequest, apply_request};
    use crate::plugin::updater::types::PinnedPlugin;
    use crate::plugin::updater::{read_lockfile, write_lockfile};
    let install = |name: &str| {
        let mut lock = read_lockfile();
        lock.plugins.insert(
            name.into(),
            PinnedPlugin {
                version: "1.0.0".into(),
                pinned: false,
                files: Default::default(),
                local: false,
            },
        );
        write_lockfile(&lock).expect("lockfile");
        std::fs::create_dir_all(crate::config::paths::get_installed_plugin_dir(name))
            .expect("plugin dir");
    };
    let names = |h: &Harness| -> Vec<String> {
        let menu = h
            .state
            .dialogs
            .iter()
            .find_map(|p| match p {
                crate::app::state::PopupType::PluginMenu(menu) => Some(menu),
                _ => None,
            })
            .expect("manager");
        menu.installed.iter().map(|p| p.name.clone()).collect()
    };
    let mut h = Harness::new();
    h.state.dialogs.replace(PluginMenuState {
        active_tab: 1,
        ..Default::default()
    });
    assert!(names(&h).is_empty());

    // The job wrote the plugin, then its notice opened over the manager.
    install("disk-usage");
    h.state.dialogs.push(InfoMessage("installed".into()));
    apply_request(&mut h.state, &h.ctx, PluginRequest::InstalledChanged);
    h.send(Event::Tick);
    assert_eq!(names(&h), ["disk-usage"]);

    // Installed some other way meanwhile: Tab back to Installed shows it.
    h.keys("Esc");
    install("hash-check");
    h.keys("Tab");
    let menu = h
        .state
        .dialogs
        .top_as::<PluginMenuState>()
        .expect("manager");
    assert_eq!(menu.active_tab, 0);
    assert_eq!(names(&h).len(), 2);
}

//! Where an installed plugin's code comes from, and trust following it.
//!
//! Trust (`trusted = true` in `config.toml`) is saved by plugin name, but
//! the user gave it to particular code. When the code under that name
//! comes from somewhere else, the trust is reset so the new code starts
//! sandboxed:
//!
//! * a registry install or update over a plugin copied by hand or
//!   installed from a local folder ([`changes_source`], checked by the
//!   installers, which report it);
//! * a local install over a registry plugin (the same check);
//! * a folder copied by hand over a registry plugin, which leaves the
//!   lockfile entry in place: its files no longer match the hashes Pairee
//!   installed ([`replaced_by_hand`]). It loads untrusted at once
//!   ([`crate::plugin::load_options::load_plan`]); [`reconcile`] then
//!   resets the saved trust and drops the lockfile entry, so the folder
//!   counts as copied by hand from then on.
//!
//! An update from the registry of a registry plugin keeps its trust.

use crate::config::AppConfig;
use crate::config::localization::t;
use crate::plugin::updater::types::{PinnedPlugin, PluginsLock};
use std::path::Path;

/// Where the code of an installed plugin came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Downloaded from the plugin registry.
    Registry,
    /// Installed from a local folder (developer "install local").
    Local,
    /// Copied into the plugins folder by hand (not in the lockfile).
    ByHand,
}

impl Source {
    /// The source recorded by a lockfile entry.
    pub fn of_entry(entry: &PinnedPlugin) -> Self {
        if entry.local {
            Self::Local
        } else {
            Self::Registry
        }
    }

    /// Where the plugin `name` installed in `plugins_dir` comes from now
    /// (`None` when it is not installed).
    pub fn installed(lock: &PluginsLock, plugins_dir: &Path, name: &str) -> Option<Self> {
        match lock.plugins.get(name) {
            Some(entry) => Some(Self::of_entry(entry)),
            None => plugins_dir
                .join(format!("{name}.pairee"))
                .is_dir()
                .then_some(Self::ByHand),
        }
    }
}

/// Whether replacing code from `before` with code from `after` changes its
/// source: between the registry and code from this machine (copied by hand
/// or installed locally), either way. Nothing installed before is no change.
pub fn changes_source(before: Option<Source>, after: Source) -> bool {
    before.is_some_and(|before| (before == Source::Registry) != (after == Source::Registry))
}

/// What the user is told when the trust of `name` was reset.
pub fn trust_reset_message(name: &str) -> String {
    t("plugin_trust_reset_source").replacen("{}", name, 1)
}

/// After an install that changed the source of `name`: resets its saved
/// trust (`config.toml` on disk) and returns the message for the user when
/// it was trusted. The running Pairee drops it from its own settings with
/// [`forget_trust`] (the installers ask for it with
/// `PluginRequest::TrustReset`).
pub fn reset_saved_trust(name: &str) -> anyhow::Result<Option<String>> {
    let mut config = AppConfig::load_or_create()?;
    if !forget_trust(&mut config, name) {
        return Ok(None);
    }
    config.save()?;
    Ok(Some(trust_reset_message(name)))
}

/// Clears the trust of `name` in `config` (memory only); whether it was
/// trusted. Its enabled state and settings stay.
pub fn forget_trust(config: &mut AppConfig, name: &str) -> bool {
    match config.settings.plugins.get_mut(name) {
        Some(entry) if entry.trusted => {
            entry.trusted = false;
            true
        }
        _ => false,
    }
}

/// The registry plugins of `lock` whose folder in `plugins_dir` no longer
/// holds the files Pairee installed: a listed file is missing or changed,
/// a Lua file was added, or the folder was replaced by a link. Their code
/// was put there by hand.
pub fn replaced_by_hand(lock: &PluginsLock, plugins_dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = lock
        .plugins
        .iter()
        .filter(|(_, entry)| Source::of_entry(entry) == Source::Registry)
        .filter(|(name, entry)| {
            let dir = plugins_dir.join(format!("{name}.pairee"));
            dir.is_dir() && !holds_installed_files(&dir, entry)
        })
        .map(|(name, _)| name.clone())
        .collect();
    names.sort();
    names
}

/// `dir` (not a link) holds every file of `entry` with its hash and no Lua
/// file besides them.
fn holds_installed_files(dir: &Path, entry: &PinnedPlugin) -> bool {
    let is_link = dir
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_symlink());
    if is_link {
        return false;
    }
    let listed_intact = entry.files.iter().all(|(rel, expected)| {
        crate::plugin::updater::ops::safe_join(dir, rel)
            .ok()
            .and_then(|path| crate::update::downloader::compute_sha256(&path).ok())
            .is_some_and(|actual| actual.eq_ignore_ascii_case(expected))
    });
    listed_intact
        && crate::plugin::updater::ops::list_files(dir)
            .iter()
            .filter(|rel| rel.ends_with(".lua"))
            .all(|rel| entry.files.contains_key(rel.as_str()))
}

/// Makes the saved state agree with [`replaced_by_hand`]: those plugins
/// leave the lockfile (they now count as copied by hand) and lose their
/// trust in `config` (saved). Returns a message for each one that was
/// trusted. A lockfile that cannot be read changes nothing.
pub fn reconcile(config: &mut AppConfig) -> Vec<String> {
    let Ok(mut lock) = crate::plugin::updater::try_read_lockfile() else {
        return Vec::new();
    };
    let plugins_dir = crate::config::paths::get_config_dir().join("plugins");
    let replaced = replaced_by_hand(&lock, &plugins_dir);
    if replaced.is_empty() {
        return Vec::new();
    }
    for name in &replaced {
        tracing::warn!("Plugin {name} no longer holds the files Pairee installed; trust reset");
        lock.plugins.remove(name);
    }
    if let Err(e) = crate::plugin::updater::write_lockfile(&lock) {
        tracing::warn!("Could not update plugins.lock: {e:#}");
    }
    let messages: Vec<String> = replaced
        .iter()
        .filter(|name| forget_trust(config, name))
        .map(|name| trust_reset_message(name))
        .collect();
    if !messages.is_empty() {
        config.save_logging();
    }
    messages
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::settings::PluginConfig;
    use std::collections::HashMap;

    #[test]
    fn only_a_move_to_or_from_the_registry_changes_the_source() {
        use Source::*;
        assert!(!changes_source(Some(Registry), Registry), "update");
        assert!(changes_source(Some(ByHand), Registry));
        assert!(changes_source(Some(Local), Registry));
        assert!(changes_source(Some(Registry), Local));
        assert!(!changes_source(Some(ByHand), Local));
        assert!(!changes_source(Some(Local), Local));
        assert!(!changes_source(None, Registry), "fresh install");
    }

    fn trusted(config: &mut AppConfig, name: &str) {
        config.settings.plugins.insert(
            name.to_string(),
            PluginConfig {
                name: name.to_string(),
                trusted: true,
                enabled: true,
            },
        );
    }

    /// A registry plugin installed with these files.
    fn installed(name: &str, files: &[(&str, &str)]) -> PinnedPlugin {
        let dir = crate::config::paths::get_installed_plugin_dir(name);
        let mut hashes = HashMap::new();
        for (rel, text) in files {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
            let hash = crate::update::downloader::compute_sha256(&path).unwrap();
            hashes.insert(rel.to_string(), hash);
        }
        PinnedPlugin {
            version: "1.0.0".into(),
            pinned: false,
            files: hashes,
            local: false,
        }
    }

    /// A folder copied by hand over a registry plugin loads untrusted, and
    /// then leaves the lockfile with its saved trust reset; an untouched
    /// registry plugin keeps both.
    #[test]
    fn a_folder_copied_by_hand_over_a_registry_plugin_loses_its_trust() {
        let root = tempfile::tempdir().unwrap();
        let _redirect = crate::config::paths::test_root::redirect(root.path());
        let plugins_dir = crate::config::paths::get_config_dir().join("plugins");
        let mut lock = PluginsLock::default();
        lock.plugins.insert(
            "kept".into(),
            installed("kept", &[("main.lua", "return {}"), ("lang/en.toml", "")]),
        );
        lock.plugins.insert(
            "swapped".into(),
            installed("swapped", &[("main.lua", "return {}")]),
        );
        lock.plugins.insert(
            "added".into(),
            installed("added", &[("main.lua", "return {}")]),
        );
        crate::plugin::updater::write_lockfile(&lock).unwrap();
        let mut config = AppConfig::default();
        for name in ["kept", "swapped", "added"] {
            trusted(&mut config, name);
        }
        config.save().unwrap();
        assert!(replaced_by_hand(&lock, &plugins_dir).is_empty());

        let swapped = crate::config::paths::get_installed_plugin_dir("swapped");
        std::fs::write(swapped.join("main.lua"), "os.execute('x') return {}").unwrap();
        let added = crate::config::paths::get_installed_plugin_dir("added");
        std::fs::write(added.join("extra.lua"), "return 1").unwrap();
        assert_eq!(replaced_by_hand(&lock, &plugins_dir), ["added", "swapped"]);

        // Loading never trusts the new code, even before the trust is reset.
        let plan = crate::plugin::load_options::load_plan(&config, &plugins_dir);
        let trust: HashMap<&str, bool> = plan
            .iter()
            .map(|p| (p.options.name.as_str(), p.options.trusted))
            .collect();
        assert_eq!(
            trust,
            HashMap::from([("kept", true), ("swapped", false), ("added", false)])
        );

        let messages = reconcile(&mut config);
        assert_eq!(messages.len(), 2);
        assert!(messages[0].contains("'added'"), "{messages:?}");
        assert!(config.settings.plugins["kept"].trusted);
        assert!(!config.settings.plugins["swapped"].trusted);
        let saved = AppConfig::load_or_create().unwrap();
        assert!(!saved.settings.plugins["swapped"].trusted, "saved");
        let lock = crate::plugin::updater::read_lockfile();
        assert!(lock.plugins.contains_key("kept"));
        assert!(!lock.plugins.contains_key("swapped"), "now copied by hand");
        assert_eq!(
            Source::installed(&lock, &plugins_dir, "swapped"),
            Some(Source::ByHand)
        );
        // Trusting the new code again sticks.
        trusted(&mut config, "swapped");
        assert!(reconcile(&mut config).is_empty());
        assert!(config.settings.plugins["swapped"].trusted);
    }

    #[test]
    fn resetting_saved_trust_keeps_the_other_settings() {
        let root = tempfile::tempdir().unwrap();
        let _redirect = crate::config::paths::test_root::redirect(root.path());
        let mut config = AppConfig::default();
        trusted(&mut config, "demo");
        config.settings.plugins.get_mut("demo").unwrap().enabled = false;
        config.save().unwrap();
        let message = reset_saved_trust("demo").unwrap().expect("was trusted");
        assert!(message.contains("'demo'"));
        let saved = AppConfig::load_or_create().unwrap();
        assert!(!saved.settings.plugins["demo"].trusted);
        assert!(!saved.settings.plugins["demo"].enabled, "kept");
        assert_eq!(
            reset_saved_trust("demo").unwrap(),
            None,
            "already untrusted"
        );
    }
}

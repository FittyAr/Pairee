//! What the host decides for each plugin before it runs: whether it loads
//! at all, its trust, Secure Mode and its user settings.
//!
//! The values come from the host's already loaded [`AppConfig`] (never from
//! a fresh `AppConfig::load_or_create()` inside a plugin task), so loading
//! plugins neither re-reads nor rewrites `config.toml`, and every plugin of
//! one load sees the same snapshot.

use crate::config::AppConfig;
use crate::config::settings::Settings;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Host decisions for one plugin, captured by its Lua runtime.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginLoadOptions {
    /// Plugin key (folder name without `.pairee`), as used in `config.toml`.
    pub name: String,
    pub trusted: bool,
    pub secure_mode: bool,
    /// `plugin_settings.<name>` from `config.toml` (string values).
    pub settings: HashMap<String, String>,
    /// What `pairee.rt` / `pairee.th` show of the host's configuration.
    pub host: HostSnapshot,
}

/// The host preferences and theme a plugin may read (`pairee.rt`,
/// `pairee.th`), copied when the plugins are (re)loaded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HostSnapshot {
    pub show_hidden: bool,
    /// `name`, `extension`, `size`, `date` or `unsorted`.
    pub sort_by: String,
    pub sort_reverse: bool,
    pub image_preview: bool,
    /// Syntax highlighting of the viewer, reused by `pairee.preview_code`.
    pub syntax: crate::syntax::SyntaxLimits,
    /// Theme name and `(key, color)` pairs of the active theme.
    pub theme_name: String,
    pub theme_colors: Vec<(String, String)>,
}

impl HostSnapshot {
    pub fn of(config: &AppConfig) -> Self {
        let settings = &config.settings;
        let theme_colors = match toml::Value::try_from(&config.theme) {
            Ok(toml::Value::Table(table)) => table
                .into_iter()
                .filter(|(key, _)| key != "name")
                .filter_map(|(key, value)| Some((key, value.as_str()?.to_string())))
                .collect(),
            _ => Vec::new(),
        };
        Self {
            show_hidden: settings.show_hidden,
            sort_by: format!("{:?}", settings.sort_field).to_lowercase(),
            sort_reverse: settings.sort_reverse,
            image_preview: settings.image_preview_enabled,
            syntax: crate::syntax::SyntaxLimits::from_settings(settings),
            theme_name: config.theme.name.clone(),
            theme_colors,
        }
    }
}

impl PluginLoadOptions {
    /// Options with no user settings (tests).
    #[cfg(test)]
    pub fn new(name: &str, trusted: bool, secure_mode: bool) -> Self {
        Self {
            name: name.to_string(),
            trusted,
            secure_mode,
            settings: HashMap::new(),
            host: HostSnapshot::default(),
        }
    }

    fn from_settings(name: &str, settings: &Settings, secure_mode: bool) -> Self {
        Self {
            name: name.to_string(),
            trusted: settings.plugins.get(name).is_some_and(|c| c.trusted),
            secure_mode,
            settings: settings
                .plugin_settings
                .get(name)
                .cloned()
                .unwrap_or_default(),
            host: HostSnapshot::default(),
        }
    }
}

/// Secure Mode as plugins see it: on when the user enabled it, when
/// `config.toml` could not be parsed (fail closed: the user's real choice
/// is unknown, so the sandbox stays on), and when Pairee runs as root on
/// Linux or macOS (`sudo pairee`), where a plugin would act as root.
pub fn effective_secure_mode(config: &AppConfig) -> bool {
    config.settings.secure_mode || config.settings_save_locked() || runs_as_root()
}

/// Pairee runs as root on Linux or macOS. An elevated Windows terminal is
/// an ordinary administrator session there, and keeps the user's choice.
fn runs_as_root() -> bool {
    cfg!(unix) && crate::fs::is_elevated()
}

/// `true` unless the user disabled `name` in the Plugin Manager.
pub fn is_enabled(settings: &Settings, name: &str) -> bool {
    settings.plugins.get(name).is_none_or(|c| c.enabled)
}

/// One plugin to load: its folder and the options it runs with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedPlugin {
    pub dir: PathBuf,
    pub options: PluginLoadOptions,
}

/// Every plugin folder under `plugins_dir` (a folder, or a link to one,
/// named `<name>.pairee`) as `(name, folder)`, sorted by name: what Pairee
/// loads, whether it is in `plugins.lock` or was copied there by hand.
pub fn plugin_folders(plugins_dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(plugins_dir) else {
        return Vec::new();
    };
    let mut folders: Vec<(String, PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter_map(|dir| {
            let name = dir
                .file_name()?
                .to_str()?
                .strip_suffix(".pairee")?
                .to_string();
            Some((name, dir))
        })
        .collect();
    folders.sort();
    folders
}

/// The enabled plugins under `plugins_dir` (folders named `<name>.pairee`),
/// with the options `config` gives them. Empty when plugins are off. A
/// registry plugin whose folder was replaced by hand is never trusted
/// (see [`crate::plugin::source`]), whatever `config` says.
pub fn load_plan(config: &AppConfig, plugins_dir: &Path) -> Vec<PlannedPlugin> {
    if !config.settings.plugins_enabled {
        return Vec::new();
    }
    let secure_mode = effective_secure_mode(config);
    let replaced = crate::plugin::updater::try_read_lockfile()
        .map(|lock| crate::plugin::source::replaced_by_hand(&lock, plugins_dir))
        .unwrap_or_default();
    plugin_folders(plugins_dir)
        .into_iter()
        .filter_map(|(name, dir)| {
            if !is_enabled(&config.settings, &name) {
                tracing::info!("Plugin {name} is disabled; not loading it");
                return None;
            }
            let mut options =
                PluginLoadOptions::from_settings(&name, &config.settings, secure_mode);
            if options.trusted && replaced.contains(&name) {
                tracing::warn!("Plugin {name} was replaced by hand; loading it untrusted");
                options.trusted = false;
            }
            options.host = HostSnapshot::of(config);
            Some(PlannedPlugin { dir, options })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::load_guard::ConfigLoadState;
    use crate::config::settings::PluginConfig;

    fn config_with(plugins: &[(&str, bool, bool)]) -> AppConfig {
        let mut config = AppConfig::default();
        for (name, trusted, enabled) in plugins {
            config.settings.plugins.insert(
                name.to_string(),
                PluginConfig {
                    name: name.to_string(),
                    trusted: *trusted,
                    enabled: *enabled,
                },
            );
        }
        config
    }

    #[test]
    fn disabled_plugins_are_not_planned() {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["on.pairee", "off.pairee", "new.pairee", "not-a-plugin"] {
            std::fs::create_dir(dir.path().join(folder)).unwrap();
        }
        let config = config_with(&[("on", true, true), ("off", true, false)]);
        let plan = load_plan(&config, dir.path());
        let names: Vec<&str> = plan.iter().map(|p| p.options.name.as_str()).collect();
        assert_eq!(names, vec!["new", "on"]);
        assert!(plan[1].options.trusted);
        assert!(!plan[0].options.trusted);
    }

    #[test]
    fn plugins_off_plans_nothing() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("a.pairee")).unwrap();
        let mut config = AppConfig::default();
        config.settings.plugins_enabled = false;
        assert!(load_plan(&config, dir.path()).is_empty());
    }

    #[test]
    fn unparsable_config_forces_secure_mode() {
        let mut config = AppConfig::default();
        // Root always runs plugins in Secure Mode.
        assert_eq!(effective_secure_mode(&config), runs_as_root());
        config.load_state = ConfigLoadState::SaveLocked;
        assert!(effective_secure_mode(&config));
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("a.pairee")).unwrap();
        assert!(load_plan(&config, dir.path())[0].options.secure_mode);
    }

    #[test]
    fn the_host_snapshot_copies_preferences_and_theme() {
        let mut config = AppConfig::default();
        config.settings.show_hidden = true;
        let host = HostSnapshot::of(&config);
        assert!(host.show_hidden);
        assert_eq!(
            host.sort_by,
            format!("{:?}", config.settings.sort_field).to_lowercase()
        );
        assert_eq!(host.theme_name, config.theme.name);
        assert!(host.theme_colors.iter().any(|(k, _)| k == "panel_fg"));
        assert!(host.theme_colors.iter().all(|(k, _)| k != "name"));
    }

    #[test]
    fn user_settings_reach_the_options() {
        let mut settings = Settings::default();
        settings.plugin_settings.insert(
            "demo".into(),
            HashMap::from([("depth".to_string(), "3".to_string())]),
        );
        let options = PluginLoadOptions::from_settings("demo", &settings, true);
        assert_eq!(options.settings.get("depth").map(String::as_str), Some("3"));
        assert!(options.secure_mode && !options.trusted);
    }

    /// As root on Unix (`sudo pairee`) plugins always run in Secure Mode.
    #[test]
    fn root_runs_plugins_in_secure_mode() {
        let config = AppConfig::default();
        assert!(!config.settings.secure_mode);
        assert_eq!(effective_secure_mode(&config), runs_as_root());
        assert_eq!(runs_as_root(), cfg!(unix) && crate::fs::is_elevated());
    }
}

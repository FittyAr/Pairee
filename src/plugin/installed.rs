//! Snapshot of installed plugins shown in the Plugin Manager.

use crate::config::settings::PluginConfig;
use crate::plugin::loader::PluginManifest;
use crate::plugin::updater::RegistryIndex;
use crate::plugin::updater::types::PluginsLock;
use std::collections::HashMap;

/// One row of the Plugin Manager "Installed" tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPlugin {
    pub name: String,
    pub version: String,
    pub pinned: bool,
    pub trusted: bool,
    /// Loaded at startup / on reload (the user can disable it).
    pub enabled: bool,
    /// Secure Mode as plugins currently see it (global, repeated per row).
    pub secure_mode: bool,
    /// Newer registry version, if any.
    pub update_available: Option<String>,
    /// Commands declared in `[permissions] commands` (Secure Mode allowlist).
    pub commands: Vec<String>,
    /// Entries of `[settings_schema]` (editable with `c` / Enter).
    pub settings: usize,
    /// Copied into the plugins folder by hand (as the plugin guide's
    /// "Testing your plugin locally" says): it is not in `plugins.lock`,
    /// so it has no registry source, cannot be pinned and is never updated.
    pub manual: bool,
}

/// Build the installed list: every plugin of `plugins.lock` and every
/// other `<name>.pairee` folder of the plugins directory (marked
/// [`InstalledPlugin::manual`]), with the trust settings, the effective
/// Secure Mode and an optional registry index (update badges, never for a
/// plugin copied by hand).
pub fn installed_rows(
    lock: &PluginsLock,
    plugins: &HashMap<String, PluginConfig>,
    secure_mode: bool,
    index: Option<&RegistryIndex>,
) -> Vec<InstalledPlugin> {
    let row = |name: &str, manifest: Option<PluginManifest>| InstalledPlugin {
        name: name.to_string(),
        version: String::new(),
        pinned: false,
        trusted: plugins.get(name).is_some_and(|p| p.trusted),
        enabled: plugins.get(name).is_none_or(|p| p.enabled),
        secure_mode,
        update_available: None,
        commands: manifest
            .as_ref()
            .map(|m| m.permissions.commands.clone())
            .unwrap_or_default(),
        settings: manifest
            .as_ref()
            .map_or(0, |m| crate::plugin::runtime::settings::specs(m).len()),
        manual: false,
    };
    let mut installed: Vec<InstalledPlugin> = lock
        .plugins
        .iter()
        .map(|(name, info)| {
            let manifest = PluginManifest::read_from_dir(
                &crate::config::paths::get_installed_plugin_dir(name),
            );
            InstalledPlugin {
                version: info.version.clone(),
                pinned: info.pinned,
                update_available: index
                    .and_then(|idx| idx.update_for(name, &info.version))
                    .map(str::to_string),
                ..row(name, manifest)
            }
        })
        .collect();
    let plugins_dir = crate::config::paths::get_config_dir().join("plugins");
    for (name, dir) in crate::plugin::load_options::plugin_folders(&plugins_dir) {
        if lock.plugins.contains_key(&name) {
            continue;
        }
        let manifest = PluginManifest::read_from_dir(&dir);
        installed.push(InstalledPlugin {
            version: manifest
                .as_ref()
                .map_or_else(|| "?".to_string(), |m| m.version.clone()),
            manual: true,
            ..row(&name, manifest)
        });
    }
    installed.sort_by(|a, b| a.name.cmp(&b.name));
    installed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::updater::PinnedPlugin;
    use crate::plugin::updater::types::RegistryPlugin;

    #[test]
    fn builds_rows_with_trust_and_updates() {
        let root = tempfile::tempdir().unwrap();
        let _redirect = crate::config::paths::test_root::redirect(root.path());
        let mut lock = PluginsLock::default();
        lock.plugins.insert(
            "zz-demo-not-installed".into(),
            PinnedPlugin {
                version: "1.0.0".into(),
                pinned: true,
                files: HashMap::new(),
                local: false,
            },
        );
        let mut plugins = HashMap::new();
        plugins.insert(
            "zz-demo-not-installed".to_string(),
            PluginConfig {
                name: "zz-demo-not-installed".into(),
                trusted: true,
                enabled: false,
            },
        );
        let mut index = RegistryIndex {
            plugins: HashMap::new(),
        };
        index.plugins.insert(
            "zz-demo-not-installed".into(),
            RegistryPlugin {
                name: "zz-demo-not-installed".into(),
                version: "1.1.0".into(),
                description: None,
                author: None,
                languages: None,
                hooks: None,
                min_pairee: None,
            },
        );
        let rows = installed_rows(&lock, &plugins, true, Some(&index));
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].manual);
        assert!(rows[0].trusted && rows[0].pinned && rows[0].secure_mode);
        assert!(!rows[0].enabled);
        assert_eq!(rows[0].update_available.as_deref(), Some("1.1.0"));
        // No badge offering a downgrade.
        lock.plugins
            .get_mut("zz-demo-not-installed")
            .unwrap()
            .version = "2.0.0".into();
        let rows = installed_rows(&lock, &plugins, true, Some(&index));
        assert_eq!(rows[0].update_available, None);
        assert!(rows[0].commands.is_empty());
        assert_eq!(rows[0].settings, 0);
    }

    /// A plugin copied into the plugins folder by hand is listed (it is
    /// loaded) as such: untrusted until trusted, no pin, no update badge
    /// even when the registry has a plugin of that name.
    #[test]
    fn plugins_copied_by_hand_are_listed_and_marked() {
        let root = tempfile::tempdir().unwrap();
        let _redirect = crate::config::paths::test_root::redirect(root.path());
        let plugins_dir = crate::config::paths::get_config_dir().join("plugins");
        let by_hand = plugins_dir.join("by-hand.pairee");
        std::fs::create_dir_all(&by_hand).unwrap();
        std::fs::write(
            by_hand.join("manifest.toml"),
            "name = \"by-hand\"\nversion = \"0.3.0\"\n[permissions]\ncommands = [\"git\"]\n",
        )
        .unwrap();
        std::fs::create_dir_all(plugins_dir.join("no-manifest.pairee")).unwrap();
        std::fs::create_dir_all(plugins_dir.join("not-a-plugin")).unwrap();
        std::fs::create_dir_all(plugins_dir.join("locked.pairee")).unwrap();
        let mut lock = PluginsLock::default();
        lock.plugins.insert(
            "locked".into(),
            PinnedPlugin {
                version: "1.0.0".into(),
                pinned: false,
                files: HashMap::new(),
                local: false,
            },
        );
        let mut index = RegistryIndex {
            plugins: HashMap::new(),
        };
        index.plugins.insert(
            "by-hand".into(),
            RegistryPlugin {
                name: "by-hand".into(),
                version: "9.0.0".into(),
                description: None,
                author: None,
                languages: None,
                hooks: None,
                min_pairee: None,
            },
        );

        let rows = installed_rows(&lock, &HashMap::new(), false, Some(&index));
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["by-hand", "locked", "no-manifest"]);
        let by_hand = &rows[0];
        assert!(by_hand.manual && !by_hand.trusted && by_hand.enabled && !by_hand.pinned);
        assert_eq!(by_hand.version, "0.3.0");
        assert_eq!(
            by_hand.update_available, None,
            "never updated from the registry"
        );
        assert_eq!(by_hand.commands, ["git"]);
        assert!(!rows[1].manual);
        assert!(rows[2].manual);
        assert_eq!(rows[2].version, "?");
    }
}

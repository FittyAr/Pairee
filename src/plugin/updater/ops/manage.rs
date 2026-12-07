//! Plugin management operations (update, remove, pin, verify). They return
//! a [`Report`] instead of printing.

use super::files::list_files;
use super::install::install;
use super::install_guard::{safe_join, validate_identifier};
use crate::plugin::updater::lockfile::{try_read_lockfile, write_lockfile};
use crate::plugin::updater::registry::{fetch_blocklist, fetch_index_with};
use crate::plugin::updater::report::Report;
use crate::plugin::updater::trust::RegistryTrust;

/// The `.pairee` folders of the plugins directory that the lockfile does
/// not list (the plugins Pairee loads without having installed them).
fn unlocked_folders(lock: &crate::plugin::updater::types::PluginsLock) -> Vec<String> {
    let plugins_dir = crate::config::paths::get_config_dir().join("plugins");
    crate::plugin::load_options::plugin_folders(&plugins_dir)
        .into_iter()
        .filter(|(name, _)| !lock.plugins.contains_key(name))
        .map(|(name, _)| format!("{name}.pairee"))
        .collect()
}

/// Updates `name`, or every non-pinned plugin with a newer registry
/// version (removing blocked ones first) when `name` is `None`.
pub async fn update(name: Option<&str>, trust: &RegistryTrust) -> anyhow::Result<Report> {
    let mut report = Report::default();
    let blocklist = fetch_blocklist(trust, &mut report).await?;
    let index = fetch_index_with(trust, &mut report).await?;
    let lock = try_read_lockfile()?;

    if let Some(n) = name {
        if let Some(reason) = blocklist.blocked.get(n) {
            anyhow::bail!("Plugin '{n}' cannot be updated because it is blocked: {reason}");
        }
        let info = lock
            .plugins
            .get(n)
            .ok_or_else(|| anyhow::anyhow!("Plugin '{n}' is not installed."))?;
        if info.pinned {
            anyhow::bail!(
                "Plugin '{n}' is pinned and cannot be updated. Unpin it first with 'pairee plugin unpin <name>'."
            );
        }
        let reg_plugin = index
            .plugins
            .get(n)
            .ok_or_else(|| anyhow::anyhow!("Plugin '{n}' not found in registry."))?;
        if reg_plugin.version == info.version {
            report.line(format!(
                "Plugin '{n}' is already up to date (v{}).",
                info.version
            ));
        } else {
            report.absorb(install(n, None, trust).await?);
        }
        return Ok(report);
    }

    let mut to_update = Vec::new();
    for (n, info) in &lock.plugins {
        if let Some(reason) = blocklist.blocked.get(n) {
            report.warn(format!(
                "Installed plugin '{n}' has been BLOCKED by registry maintainers: {reason}. Removing it for safety."
            ));
            if let Err(e) = remove(n) {
                report.warn(format!("Failed to remove blocked plugin '{n}': {e:#}"));
            }
            continue;
        }
        if info.pinned {
            report.line(format!("Skipping pinned plugin '{n}'."));
            continue;
        }
        if index.update_for(n, &info.version).is_some() {
            to_update.push(n.clone());
        }
    }
    if to_update.is_empty() {
        report.line("All plugins are up to date.");
        return Ok(report);
    }
    let mut updated = 0;
    for n in to_update {
        report.line(format!("Updating '{n}'..."));
        match install(&n, None, trust).await {
            Ok(r) => {
                report.absorb(r);
                updated += 1;
            }
            Err(e) => report.warn(format!("Failed to update '{n}': {e:#}")),
        }
    }
    report.line(format!("Updated {updated} plugin(s)."));
    Ok(report)
}

/// Uninstalls `name`: its folder, its lockfile entry, its data folder and
/// its `config.toml` entries (a leftover `trusted = true` would silently
/// trust a different plugin installed under that name later). A plugin
/// copied into the plugins folder by hand (not in the lockfile) is removed
/// the same way; when its folder is a link, only the link goes.
pub fn remove(name: &str) -> anyhow::Result<Report> {
    validate_identifier("name", name)?;
    let mut lock = try_read_lockfile()?;
    let plugins_dir = crate::config::paths::get_installed_plugin_dir(name);
    let locked = lock.plugins.remove(name).is_some();
    let is_link = plugins_dir
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_symlink());
    if !locked && !plugins_dir.is_dir() {
        anyhow::bail!("Plugin '{}' is not installed", name);
    }
    if is_link {
        remove_link(&plugins_dir)?;
    } else if plugins_dir.exists() {
        std::fs::remove_dir_all(&plugins_dir)?;
    }
    if locked {
        write_lockfile(&lock)?;
    }
    let mut report = Report::default();
    for data_dir in [
        crate::config::paths::get_plugin_data_dir(name),
        // Older versions kept the data under the folder name.
        crate::config::paths::get_plugin_data_dir(&format!("{name}.pairee")),
    ] {
        if data_dir.exists()
            && let Err(e) = std::fs::remove_dir_all(&data_dir)
        {
            report.warn(format!("Could not remove {}: {e}", data_dir.display()));
        }
    }
    if let Err(e) = crate::plugin::manager::toggles::forget_saved(name) {
        report.warn(format!("Could not clear the settings of '{name}': {e:#}"));
    }
    report.line(format!("Removed plugin '{name}'."));
    Ok(report)
}

/// Removes the link `path` (to a folder) itself, never what it points to.
fn remove_link(path: &std::path::Path) -> std::io::Result<()> {
    // A link to a folder is removed as a file on Unix and as a folder on
    // Windows (directory symbolic links and junctions).
    std::fs::remove_file(path).or_else(|_| std::fs::remove_dir(path))
}

pub fn pin(name: &str, pinned: bool) -> anyhow::Result<Report> {
    let mut lock = try_read_lockfile()?;
    let plugin = lock
        .plugins
        .get_mut(name)
        .ok_or_else(|| anyhow::anyhow!("Plugin '{}' is not installed", name))?;
    plugin.pinned = pinned;
    write_lockfile(&lock)?;
    let mut report = Report::default();
    report.line(format!("Set pin status of plugin '{name}' to {pinned}."));
    Ok(report)
}

/// Re-hashes every installed file against the lockfile. Fails (with the
/// full report in the error) when anything is missing, changed, blocked, or
/// present without being in the lockfile: files in a plugin folder it does
/// not list, and `.pairee` folders it does not know (code Pairee would load
/// without ever having checked it).
pub async fn verify(trust: &RegistryTrust) -> anyhow::Result<Report> {
    let lock = try_read_lockfile()?;
    let mut report = Report::default();
    let mut clean = true;
    report.line("Verifying installed plugins...");
    let blocklist = fetch_blocklist(trust, &mut report).await?;

    for (name, info) in &lock.plugins {
        if let Some(reason) = blocklist.blocked.get(name) {
            report.line(format!(
                "  ✗ Plugin '{name}' is BLOCKED by registry maintainers: {reason}"
            ));
            clean = false;
        }
        report.line(format!("Plugin: {name} v{}", info.version));
        let plugin_path = crate::config::paths::get_installed_plugin_dir(name);
        for (rel_path, expected_hash) in &info.files {
            let Ok(file_path) = safe_join(&plugin_path, rel_path) else {
                clean = false;
                report.line(format!("  ✗ Unsafe path in the lockfile: {rel_path}"));
                continue;
            };
            let line = match crate::update::downloader::compute_sha256(&file_path) {
                Ok(actual) if actual.eq_ignore_ascii_case(expected_hash) => {
                    format!("  ✓ {rel_path} verified.")
                }
                Ok(actual) => {
                    clean = false;
                    format!(
                        "  ✗ Hash mismatch in {rel_path}: expected {expected_hash}, got {actual}"
                    )
                }
                Err(_) if !file_path.exists() => {
                    clean = false;
                    format!("  ✗ Missing file: {rel_path}")
                }
                Err(e) => {
                    clean = false;
                    format!("  ✗ Failed to calculate hash for {rel_path}: {e:#}")
                }
            };
            report.line(line);
        }
        for extra in list_files(&plugin_path)
            .into_iter()
            .filter(|rel| !info.files.contains_key(rel))
        {
            clean = false;
            report.line(format!("  ✗ Unlisted file (not in plugins.lock): {extra}"));
        }
    }
    for folder in unlocked_folders(&lock) {
        clean = false;
        report.line(format!(
            "✗ Plugin folder '{folder}' is not in plugins.lock: it is loaded but was never verified."
        ));
    }

    if clean {
        report.line("All plugins verified successfully (integrity clean).");
        Ok(report)
    } else {
        anyhow::bail!("{report}\nIntegrity verification failed for one or more plugins.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hand_copied(name: &str) -> std::path::PathBuf {
        let dir = crate::config::paths::get_installed_plugin_dir(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.lua"), "return {}").unwrap();
        dir
    }

    /// A plugin copied by hand (not in the lockfile) uninstalls like an
    /// installed one: folder, data and trust go, the lockfile stays as it was.
    #[test]
    fn a_plugin_copied_by_hand_can_be_uninstalled() {
        let root = tempfile::tempdir().unwrap();
        let _redirect = crate::config::paths::test_root::redirect(root.path());
        let dir = hand_copied("by-hand");
        let data = crate::config::paths::get_plugin_data_dir("by-hand");
        std::fs::create_dir_all(&data).unwrap();
        let mut config = crate::config::AppConfig::default();
        crate::plugin::manager::toggles::flip(
            &mut config,
            "by-hand",
            crate::plugin::manager::toggles::PluginToggle::Trust,
        );
        remove("by-hand").unwrap();
        assert!(!dir.exists() && !data.exists());
        let saved = crate::config::AppConfig::load_or_create().unwrap();
        assert!(
            !saved.settings.plugins.contains_key("by-hand"),
            "trust forgotten"
        );
        assert!(
            !crate::config::paths::get_config_dir()
                .join("plugins.lock")
                .exists(),
            "no lockfile written for it"
        );
        assert!(remove("by-hand").is_err(), "gone now");
        assert!(remove("never-there").is_err());
    }

    /// A plugin folder that is a link (a development copy linked into the
    /// plugins folder) loses only the link: the sources stay.
    #[cfg(unix)]
    #[test]
    fn uninstalling_a_linked_plugin_keeps_its_sources() {
        let root = tempfile::tempdir().unwrap();
        let _redirect = crate::config::paths::test_root::redirect(root.path());
        let sources = root.path().join("dev").join("linked");
        std::fs::create_dir_all(&sources).unwrap();
        std::fs::write(sources.join("main.lua"), "return {}").unwrap();
        let link = crate::config::paths::get_installed_plugin_dir("linked");
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&sources, &link).unwrap();
        remove("linked").unwrap();
        assert!(link.symlink_metadata().is_err(), "the link is gone");
        assert!(sources.join("main.lua").exists(), "the sources are kept");
    }

    #[test]
    fn verify_lists_plugins_copied_by_hand() {
        let root = tempfile::tempdir().unwrap();
        let _redirect = crate::config::paths::test_root::redirect(root.path());
        hand_copied("by-hand");
        let lock = crate::plugin::updater::types::PluginsLock::default();
        assert_eq!(unlocked_folders(&lock), ["by-hand.pairee"]);
    }
}

use super::progress_status;
use crate::app::state::DevProgress;
use crate::config::localization::t;
use tokio::sync::mpsc::UnboundedSender;

/// Lints the plugin in `path` and returns the report text (the caller
/// prints or shows it; nothing is written to stdout here).
pub fn lint_with_progress(
    path: &std::path::Path,
    progress: Option<UnboundedSender<DevProgress>>,
) -> anyhow::Result<String> {
    progress_status(&progress, t("plugin_dev_progress_reading_manifest"));
    let manifest_path = path.join("manifest.toml");
    if !manifest_path.exists() {
        anyhow::bail!(t("plugin_dev_lint_err_manifest").trim().to_string());
    }
    let content = std::fs::read_to_string(&manifest_path)?;

    let manifest = crate::plugin::loader::PluginManifest::parse(&content)?;

    if manifest
        .default_language
        .as_ref()
        .is_none_or(|l| l.trim().is_empty())
    {
        anyhow::bail!(t("plugin_dev_lint_err_default_lang"));
    }

    let mut out = t("plugin_dev_lint_start").replace("{}", &manifest.name);
    // Packaging refuses a name or author that is not a registry identifier.
    let mut warnings = 0;
    for error in super::identifier_errors(&manifest) {
        out.push_str(&t("plugin_dev_lint_err_identifier").replace("{}", &error));
        warnings += 1;
    }

    progress_status(&progress, t("plugin_dev_progress_checking_lua"));
    let main_path = path.join("main.lua");
    if !main_path.exists() {
        anyhow::bail!(t("plugin_dev_lint_err_lua").trim().to_string());
    }
    let lua_code = std::fs::read_to_string(&main_path)?;

    // Basic forbidden pattern linting
    if !manifest.requires_trust.unwrap_or(false) {
        let forbidden = ["os.execute", "io.open", "os.system", "dofile", "loadfile"];
        for f in &forbidden {
            if lua_code.contains(f) {
                out.push_str(&t("plugin_dev_lint_warn_unsafe").replace("{}", f));
                warnings += 1;
            }
        }
    }

    for problem in key_problems(&manifest) {
        out.push_str(&t("plugin_dev_lint_warn_key").replace("{}", &problem));
        warnings += 1;
    }

    if warnings == 0 {
        out.push_str(&t("plugin_dev_lint_ok"));
    } else {
        out.push_str(&t("plugin_dev_lint_warn_total").replace("{}", &warnings.to_string()));
    }
    Ok(out)
}

/// Puts the commands a plugin had registered back when dropped: linting
/// registers the manifest's commands to build a keymap with them, and must
/// leave the keymap as it was (a loaded plugin keeps its commands, an
/// unloaded one gets none).
struct RestoreCommands {
    plugin: String,
    previous: Vec<crate::keybindings::plugin_commands::PluginCommand>,
}

impl RestoreCommands {
    fn of(plugin: &str) -> Self {
        let previous = crate::keybindings::plugin_commands::active()
            .into_iter()
            .map(|(_, command)| command)
            .filter(|command| command.plugin == plugin)
            .collect();
        Self {
            plugin: plugin.to_string(),
            previous,
        }
    }
}

impl Drop for RestoreCommands {
    fn drop(&mut self) {
        use crate::keybindings::plugin_commands as commands;
        if self.previous.is_empty() {
            commands::unregister(&self.plugin);
        } else {
            commands::register(&self.plugin, std::mem::take(&mut self.previous));
        }
    }
}

/// Key problems of the plugin's commands in each built-in preset: invalid
/// chords, and suggested keys that preset already uses (they would stay
/// unbound there), as `[preset] detail`.
pub fn key_problems(manifest: &crate::plugin::loader::PluginManifest) -> Vec<String> {
    use crate::keybindings::embedded::PRESETS;
    use crate::keybindings::loader::{KeymapSpec, build_shipped_keymap};
    use crate::keybindings::plugin_commands;
    let _restore = RestoreCommands::of(&manifest.name);
    plugin_commands::register(&manifest.name, manifest.keymap_commands());
    let plugins: Vec<_> = plugin_commands::active()
        .into_iter()
        .filter(|(_, c)| c.plugin == manifest.name)
        .collect();
    let keybindings = crate::config::keybindings::KeybindingsConfig::default();
    let prefix = format!("plugin.{}.", manifest.name);
    let mut out = Vec::new();
    for (preset, _) in PRESETS {
        let map = build_shipped_keymap(&KeymapSpec {
            preset,
            keybindings: &keybindings,
            yazi_letters: false,
            plugins: plugins.clone(),
        });
        let report = map.report;
        out.extend(
            report
                .errors
                .iter()
                .chain(&report.conflicts)
                .filter(|p| p.contains(&prefix))
                .map(|p| format!("[{preset}] {p}")),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggested_keys_taken_by_a_preset_are_reported_per_preset() {
        let manifest = crate::plugin::loader::PluginManifest::parse(
            "name = \"lint-demo\"
version = \"1\"
             [[commands]]
id = \"go\"
[commands.keys]
default = \"F5\"
neovim = \"<leader>pg\"
",
        )
        .unwrap();
        let problems = key_problems(&manifest);
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("[norton]") && p.contains("'F5'"))
        );
        assert!(
            !problems.iter().any(|p| p.starts_with("[neovim]")),
            "{problems:?}"
        );
    }

    #[test]
    fn linting_leaves_the_keymap_commands_as_they_were() {
        use crate::keybindings::plugin_commands as commands;
        let manifest = |title: &str| {
            crate::plugin::loader::PluginManifest::parse(&format!(
                "name = \"lint-keep\"\nversion = \"1\"\n[[commands]]\nid = \"go\"\ntitle = {title:?}\n"
            ))
            .unwrap()
        };
        let mine = |plugin: &str| {
            commands::active()
                .into_iter()
                .filter(|(_, c)| c.plugin == plugin)
                .map(|(_, c)| c.title)
                .collect::<Vec<_>>()
        };
        key_problems(&manifest("Linted"));
        assert!(mine("lint-keep").is_empty(), "an unloaded plugin gets none");
        commands::register("lint-keep", manifest("Loaded").keymap_commands());
        key_problems(&manifest("Linted"));
        assert_eq!(
            mine("lint-keep"),
            ["Loaded"],
            "a loaded plugin keeps its own"
        );
    }
}

use super::super::{progress_progress, progress_status};
use super::license::AskLicense;
use super::registry_repo::fetch_or_clone_registry;
use super::validate::validate_for_publish_with_progress;
use crate::app::state::DevProgress;
use crate::config::localization::t;
use crate::plugin::loader::PluginManifest;
use std::collections::HashMap;
use std::path::Path;
use tokio::sync::mpsc::UnboundedSender;

/// CLI packaging: `ask_license` asks for a license name when needed.
pub fn package_to_registry(
    plugin_dir: &Path,
    ask_license: AskLicense<'_>,
) -> anyhow::Result<String> {
    package_impl(plugin_dir, None, ask_license)
}

/// TUI packaging with progress updates (never prompts on the terminal).
pub fn package_to_registry_with_progress(
    plugin_dir: &Path,
    progress: Option<UnboundedSender<DevProgress>>,
) -> anyhow::Result<String> {
    package_impl(plugin_dir, progress, None)
}

fn package_impl(
    plugin_dir: &Path,
    progress: Option<UnboundedSender<DevProgress>>,
    ask_license: AskLicense<'_>,
) -> anyhow::Result<String> {
    // 1. Validate the plugin
    if let Err(err_msg) = validate_for_publish_with_progress(plugin_dir, progress.clone()) {
        anyhow::bail!(t("plugin_dev_validation_failed").replace("{}", &err_msg));
    }

    let manifest_path = plugin_dir.join("manifest.toml");
    progress_status(&progress, t("plugin_dev_progress_reading_manifest"));
    let content = std::fs::read_to_string(&manifest_path)?;
    let mut manifest = PluginManifest::parse(&content)?;
    // Name and author become folder names: check them before anything is
    // fetched, written or deleted.
    let temp_dir = crate::plugin::developer_tool::temp_registry_dir();
    let dest_plugin_dir = crate::plugin::developer_tool::registry_plugin_dir(&temp_dir, &manifest)?;
    // The author's folder is never modified: the license and the checksums
    // go into the registry copy only.
    let license = super::license::resolve_license(plugin_dir, &manifest, ask_license);
    manifest.license = Some(license.name.clone());

    // 2. Clone or update the registry repo in temporary directory
    progress_status(&progress, t("plugin_dev_progress_fetching_registry"));
    let _repo = fetch_or_clone_registry(&temp_dir)?;

    // 3. Copy plugin files to the cloned repo
    if dest_plugin_dir.exists() {
        let _ = std::fs::remove_dir_all(&dest_plugin_dir);
    }
    std::fs::create_dir_all(&dest_plugin_dir)?;
    let mut files_hash = copy_plugin_files(plugin_dir, &dest_plugin_dir, &progress)?;
    if let Some(text) = &license.generated_file {
        let file = dest_plugin_dir.join("LICENSE");
        std::fs::write(&file, text)?;
        files_hash.insert(
            "LICENSE".to_string(),
            crate::update::downloader::compute_sha256(&file)?,
        );
    }
    write_checksums(&content, &license.name, &dest_plugin_dir, &files_hash)?;

    // 4. Update registry/index.toml
    progress_status(&progress, t("plugin_dev_progress_updating_index"));
    update_index(&temp_dir.join("registry").join("index.toml"), &manifest)?;

    let success_msg = t("plugin_dev_pack_success")
        .replace("{}", &manifest.name)
        .replace("{v}", &manifest.version);
    Ok(format!(
        "{}\nPath: {}",
        success_msg,
        dest_plugin_dir.display()
    ))
}

/// Copies the plugin files, returning the SHA-256 of each relative path.
fn copy_plugin_files(
    plugin_dir: &Path,
    dest_plugin_dir: &Path,
    progress: &Option<UnboundedSender<DevProgress>>,
) -> anyhow::Result<HashMap<String, String>> {
    let mut files_hash = HashMap::new();
    let files = crate::plugin::loader::get_plugin_files(plugin_dir);
    let total_files = files.len().max(1);
    progress_status(progress, t("plugin_dev_progress_copying_files"));
    // The manifest is published with its `[files]` table (it cannot list
    // its own hash) and `sha256.sum` is generated here.
    let files: Vec<_> = files
        .into_iter()
        .filter(|(rel, _)| rel != "manifest.toml" && rel != "sha256.sum")
        .collect();
    for (idx, (rel_path, src_file_path)) in files.into_iter().enumerate() {
        progress_progress(
            progress,
            t("plugin_dev_progress_copying_file")
                .replace("{}", &rel_path)
                .replace("{n}", &(idx + 1).to_string())
                .replace("{t}", &total_files.to_string()),
            idx + 1,
            total_files,
        );
        let dest_file_path = dest_plugin_dir.join(&rel_path);
        if let Some(parent) = dest_file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&src_file_path, &dest_file_path)?;

        let hash = crate::update::downloader::compute_sha256(&dest_file_path)?;
        files_hash.insert(rel_path, hash);
    }
    Ok(files_hash)
}

/// Writes `sha256.sum` and the published manifest: the author's manifest
/// text with `license` set and its `[files]` table **replaced** by the
/// checksums (a second `[files]` table would not parse).
fn write_checksums(
    source_manifest: &str,
    license: &str,
    dest_plugin_dir: &Path,
    files_hash: &HashMap<String, String>,
) -> anyhow::Result<()> {
    let mut sha_content = String::new();
    let sorted: std::collections::BTreeMap<_, _> = files_hash.iter().collect();
    for (f, h) in &sorted {
        sha_content.push_str(&format!("{}  {}\n", h, f));
    }
    std::fs::write(dest_plugin_dir.join("sha256.sum"), sha_content)?;
    std::fs::write(
        dest_plugin_dir.join("manifest.toml"),
        published_manifest(source_manifest, license, files_hash)?,
    )?;
    Ok(())
}

/// `source` with `license` set and `[files]` replaced by `files_hash`.
/// Everything else (comments, key order, inline arrays and tables) stays
/// byte for byte, so the registry diff of a new version shows only what
/// the author changed.
///
/// `license` is changed where the manifest reads it (`[plugin]` wins over
/// the top level), and only when it differs; a missing one is added inside
/// `[plugin]` when there is one, else at the top level.
fn published_manifest(
    source: &str,
    license: &str,
    files_hash: &HashMap<String, String>,
) -> anyhow::Result<String> {
    use toml_edit::{DocumentMut, Item, Table, TableLike, Value};
    let mut doc: DocumentMut = source.parse()?;

    /// Sets `license` in `table`, keeping the comments around an old value.
    fn set_license(table: &mut dyn TableLike, license: &str) {
        match table.get_mut("license").and_then(Item::as_value_mut) {
            Some(old) if old.as_str() == Some(license) => {}
            Some(old) => {
                let decor = old.decor().clone();
                *old = Value::from(license);
                *old.decor_mut() = decor;
            }
            None => {
                table.insert("license", toml_edit::value(license));
            }
        }
    }
    let root = doc.as_table_mut();
    let has = |table: Option<&dyn TableLike>| table.is_some_and(|t| t.contains_key("license"));
    let plugin_has = has(root.get("plugin").and_then(Item::as_table_like));
    let root_has = root.contains_key("license");
    match root.get_mut("plugin").and_then(Item::as_table_like_mut) {
        Some(plugin) if plugin_has || !root_has => set_license(plugin, license),
        _ => set_license(root, license),
    }

    // The checksums, in path order. An existing `[files]` table is edited in
    // place: a file that is still there keeps its line (only the hash
    // changes), a file that is gone loses it and a new one is added at the
    // end, so the diff shows just the files that changed.
    let sorted: std::collections::BTreeMap<_, _> = files_hash.iter().collect();
    // Paths are written quoted (`"LICENSE" = ...`), like every registry
    // manifest, whether or not TOML would need the quotes.
    let quoted_key = |path: &str| -> anyhow::Result<toml_edit::Key> {
        Ok(Value::from(path).to_string().trim().parse()?)
    };
    match root.get_mut("files").and_then(Item::as_table_mut) {
        Some(old) => {
            let gone: Vec<String> = old
                .iter()
                .map(|(key, _)| key.to_string())
                .filter(|key| !files_hash.contains_key(key))
                .collect();
            for key in gone {
                old.remove(&key);
            }
            for (path, hash) in sorted {
                match old.get_mut(path).and_then(Item::as_value_mut) {
                    Some(value) if value.as_str() == Some(hash.as_str()) => {}
                    Some(value) => {
                        let decor = value.decor().clone();
                        *value = Value::from(hash.as_str());
                        *value.decor_mut() = decor;
                    }
                    None => {
                        old.insert_formatted(&quoted_key(path)?, toml_edit::value(hash.as_str()));
                    }
                }
            }
        }
        None => {
            let mut files = Table::new();
            for (path, hash) in sorted {
                files.insert_formatted(&quoted_key(path)?, toml_edit::value(hash.as_str()));
            }
            files.set_position(Some(isize::MAX));
            if !source.trim().is_empty() {
                files.decor_mut().set_prefix("\n");
            }
            root.insert("files", Item::Table(files));
        }
    }
    // One final newline: blank lines that ended the author's file would
    // otherwise end up after the `[files]` table appended to it.
    let mut text = doc.to_string().trim_end_matches(['\n', '\r']).to_string();
    text.push('\n');
    Ok(text)
}

/// Adds or replaces the plugin entry of `registry/index.toml`. Only that
/// entry changes: the header keys (`schema_version`, `generated_at`), the
/// other entries, their order and formatting stay byte for byte, so the
/// pull request shows just this plugin.
fn update_index(index_path: &Path, manifest: &PluginManifest) -> anyhow::Result<()> {
    let content = if index_path.exists() {
        std::fs::read_to_string(index_path)?
    } else {
        std::fs::create_dir_all(index_path.parent().unwrap())?;
        String::new()
    };
    // An unreadable index is an error: an empty one would drop every
    // other plugin from the registry in the next commit.
    let text = index_with_entry(&content, manifest).map_err(|e| {
        anyhow::anyhow!(
            "{}",
            t("plugin_dev_err_bad_index")
                .replacen("{}", &index_path.display().to_string(), 1)
                .replacen("{}", &e, 1)
        )
    })?;
    std::fs::write(index_path, text)?;
    Ok(())
}

/// `index` (the text of `registry/index.toml`, empty for a new one) with
/// the `[plugins.<name>]` entry of `manifest` added at the end or replaced
/// where it is. The error is why the index cannot be read.
fn index_with_entry(index: &str, manifest: &PluginManifest) -> Result<String, String> {
    use toml_edit::{Array, DocumentMut, Item, Table, value};
    if !index.trim().is_empty() {
        toml::from_str::<crate::plugin::updater::RegistryIndex>(index)
            .map_err(|e| e.to_string())?;
    }
    let mut doc: DocumentMut = index
        .parse()
        .map_err(|e: toml_edit::TomlError| e.to_string())?;
    let plugins = doc
        .entry("plugins")
        .or_insert_with(|| {
            let mut table = Table::new();
            table.set_implicit(true);
            Item::Table(table)
        })
        .as_table_mut()
        .ok_or_else(|| "`plugins` is not a table".to_string())?;

    let mut entry = Table::new();
    entry.insert("name", value(&manifest.name));
    entry.insert("version", value(&manifest.version));
    if let Some(description) = &manifest.description {
        entry.insert("description", value(description));
    }
    if let Some(author) = &manifest.author {
        entry.insert("author", value(author));
    }
    if let Some(languages) = &manifest.languages {
        entry.insert("languages", value(languages.iter().collect::<Array>()));
    }
    // The manifest does not declare the hook events a plugin handles; its
    // `[keybindings]` actions are not hooks, so no `hooks` key is written.
    if let Some(min_pairee) = &manifest.min_pairee {
        entry.insert("min_pairee", value(min_pairee));
    }
    match plugins.get(&manifest.name).and_then(Item::as_table) {
        // Same place in the file, same spacing before its header.
        Some(old) => {
            entry.set_position(old.position());
            *entry.decor_mut() = old.decor().clone();
        }
        // After everything else, one blank line before its header.
        None => {
            entry.set_position(Some(isize::MAX));
            if !index.trim().is_empty() {
                entry.decor_mut().set_prefix("\n");
            }
        }
    }
    let plugins = doc["plugins"].as_table_mut().expect("checked above");
    plugins.insert(&manifest.name, Item::Table(entry));
    let mut text = doc.to_string();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keybinding_actions_are_not_listed_as_hooks() {
        let manifest = PluginManifest::parse(
            "name = \"demo\"
version = \"1.0.0\"
[keybindings]
\"ctrl+h\" = \"hello\"
",
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let index_path = dir.path().join("registry").join("index.toml");
        update_index(&index_path, &manifest).unwrap();
        let index: crate::plugin::updater::RegistryIndex =
            toml::from_str(&std::fs::read_to_string(&index_path).unwrap()).unwrap();
        assert_eq!(index.plugins["demo"].hooks, None);
    }

    #[test]
    fn a_broken_index_is_an_error_not_an_empty_registry() {
        let manifest = PluginManifest::parse("name = \"demo\"\nversion = \"1.0.0\"\n").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let index_path = dir.path().join("index.toml");
        std::fs::write(&index_path, "[plugins.other\nbroken").unwrap();
        assert!(update_index(&index_path, &manifest).is_err());
        assert_eq!(
            std::fs::read_to_string(&index_path).unwrap(),
            "[plugins.other\nbroken"
        );
    }

    #[test]
    fn packaged_files_exclude_the_manifest_and_hidden_files() {
        let src = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(src.path().join("lang")).unwrap();
        for f in ["manifest.toml", "main.lua", "lang/en.toml", ".env"] {
            std::fs::write(src.path().join(f), "x = 1\n").unwrap();
        }
        let hashes = copy_plugin_files(src.path(), dest.path(), &None).unwrap();
        let mut keys: Vec<_> = hashes.keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["lang/en.toml", "main.lua"]);
        write_checksums(
            "name = \"x\"\nversion = \"1\"\n",
            "MIT",
            dest.path(),
            &hashes,
        )
        .unwrap();
        let written = std::fs::read_to_string(dest.path().join("manifest.toml")).unwrap();
        let parsed: crate::plugin::updater::types::RegistryPluginManifestWrapper =
            toml::from_str(&written).unwrap();
        assert_eq!(parsed.files.unwrap().len(), 2);
    }

    #[test]
    fn an_existing_files_table_is_replaced_and_the_license_set() {
        let source = "name = \"demo\"\nversion = \"1\"\n\n[files]\n\"old.lua\" = \"00\"\n";
        let hashes: HashMap<String, String> = [("main.lua".to_string(), "ab".to_string())].into();
        let text = published_manifest(source, "MIT", &hashes).unwrap();
        let parsed: crate::plugin::updater::types::RegistryPluginManifestWrapper =
            toml::from_str(&text).unwrap();
        assert_eq!(
            parsed.files.unwrap().keys().collect::<Vec<_>>(),
            ["main.lua"]
        );
        assert_eq!(
            PluginManifest::parse(&text).unwrap().license.as_deref(),
            Some("MIT")
        );
        let nested = "[plugin]\nname = \"demo\"\nversion = \"1\"\n";
        let text = published_manifest(nested, "Apache-2.0", &hashes).unwrap();
        assert_eq!(
            PluginManifest::parse(&text).unwrap().license.as_deref(),
            Some("Apache-2.0")
        );
    }

    #[test]
    fn a_published_files_table_changes_only_the_files_that_changed() {
        let source = "name = \"demo\"\n\n[files]\n\"LICENSE\" = \"11\"\n\"gone.lua\" = \"22\"\n\"main.lua\" = \"33\"\n";
        let hashes: HashMap<String, String> = [
            ("LICENSE".to_string(), "11".to_string()),
            ("main.lua".to_string(), "44".to_string()),
            ("new.lua".to_string(), "55".to_string()),
        ]
        .into();
        let text = published_manifest(source, "MIT", &hashes).unwrap();
        assert_eq!(
            text,
            "name = \"demo\"\nlicense = \"MIT\"\n\n[files]\n\"LICENSE\" = \"11\"\n\"main.lua\" = \"44\"\n\"new.lua\" = \"55\"\n"
        );
        assert_eq!(published_manifest(&text, "MIT", &hashes).unwrap(), text);
    }

    #[test]
    fn a_files_table_added_to_a_manifest_ending_in_a_blank_line_ends_the_file() {
        let source = "name = \"demo\"\nlicense = \"MIT\"\n\n";
        let hashes: HashMap<String, String> = [("main.lua".to_string(), "ab".to_string())].into();
        assert_eq!(
            published_manifest(source, "MIT", &hashes).unwrap(),
            "name = \"demo\"\nlicense = \"MIT\"\n\n[files]\n\"main.lua\" = \"ab\"\n"
        );
    }

    /// An author's manifest as written: comments, its own key order,
    /// inline arrays and a `settings_schema` of inline tables.
    const AUTHOR_MANIFEST: &str = r#"# disk-usage: what fills a folder.
name = "disk-usage"
version = "1.2.1"   # bumped for the Quick View fix
description = "Disk usage."
author = "FittyAr"
license = "MIT"
languages = ["en", "es"]
min_pairee = "0.11.0"

# The plugin spawns the `du` binary.
[permissions]
# Programs this plugin may spawn when Secure Mode is on.
commands = ["du"]

[settings_schema]
depth = { type = "integer", default = 1, description = "How deep to go" }
sort = { type = "string", default = "size" }

[files]
"old.lua" = "00"

[keybindings]
"ctrl+alt+u" = "show"
"#;

    /// Packaging publishes the author's manifest text: only `license`
    /// (when it changes) and the `[files]` table differ, and the result
    /// is still a manifest the installer reads.
    #[test]
    fn the_published_manifest_keeps_the_authors_text() {
        let hashes: HashMap<String, String> = [
            ("main.lua".to_string(), "ab".to_string()),
            ("lang/en.toml".to_string(), "cd".to_string()),
        ]
        .into();
        let files = "[files]\n\"lang/en.toml\" = \"cd\"\n\"main.lua\" = \"ab\"\n";
        let expected = AUTHOR_MANIFEST.replace("[files]\n\"old.lua\" = \"00\"\n", files);

        let same = published_manifest(AUTHOR_MANIFEST, "MIT", &hashes).unwrap();
        assert_eq!(same, expected);
        let again = published_manifest(&same, "MIT", &hashes).unwrap();
        assert_eq!(again, same, "stable from one run to the next");

        let other = published_manifest(AUTHOR_MANIFEST, "Apache-2.0", &hashes).unwrap();
        assert_eq!(
            other,
            expected.replace("license = \"MIT\"", "license = \"Apache-2.0\"")
        );
        let parsed = PluginManifest::parse(&other).unwrap();
        assert_eq!(parsed.license.as_deref(), Some("Apache-2.0"));
        assert_eq!(parsed.permissions.commands, ["du"]);
        let wrapper: crate::plugin::updater::types::RegistryPluginManifestWrapper =
            toml::from_str(&other).unwrap();
        assert_eq!(wrapper.files.unwrap(), hashes);

        // No license and no `[files]` yet: both are added, nothing else moves.
        let bare =
            "# demo\nname = \"demo\" # the name\nversion = \"1\"\n\n[permissions]\ncommands = []\n";
        let text = published_manifest(bare, "MIT", &hashes).unwrap();
        assert_eq!(
            text,
            "# demo\nname = \"demo\" # the name\nversion = \"1\"\nlicense = \"MIT\"\n\n\
             [permissions]\ncommands = []\n\n"
                .to_string()
                + files
        );
    }

    #[test]
    fn registry_folders_need_plain_names() {
        let temp = Path::new("reg");
        for (name, author) in [
            ("../../x", "me"),
            ("ok", "../x"),
            ("ok", "Jane Doe"),
            ("C:x", "me"),
        ] {
            let manifest = PluginManifest::parse(&format!(
                "name = {name:?}\nversion = \"1\"\nauthor = {author:?}\n"
            ))
            .unwrap();
            assert!(
                crate::plugin::developer_tool::registry_plugin_dir(temp, &manifest).is_err(),
                "{name} {author}"
            );
        }
        let manifest =
            PluginManifest::parse("name = \"demo\"\nversion = \"1\"\nauthor = \"Bob\"\n").unwrap();
        assert_eq!(
            crate::plugin::developer_tool::registry_plugin_dir(temp, &manifest).unwrap(),
            temp.join("registry").join("plugins/b/Bob/demo")
        );
    }

    /// The registry's index as published: header keys, an empty
    /// `[plugins]` table, inline arrays, entries in name order.
    const PUBLISHED_INDEX: &str = "schema_version = \"1\"
generated_at = \"2026-10-15T00:32:52Z\"

[plugins]

[plugins.archive-inspect]
name = \"archive-inspect\"
version = \"1.1.0\"
description = \"Preview archives.\"
author = \"FittyAr\"
languages = [\"en\", \"es\"]
min_pairee = \"0.11.0\"

[plugins.disk-usage]
name = \"disk-usage\"
version = \"1.2.0\"
description = \"Disk usage.\"
author = \"FittyAr\"
languages = [\"en\", \"es\"]
min_pairee = \"0.11.0\"

[plugins.recent-files]
name = \"recent-files\"
version = \"1.1.0\"
author = \"FittyAr\"
min_pairee = \"0.11.0\"
";

    fn manifest(name: &str, version: &str) -> PluginManifest {
        PluginManifest::parse(&format!(
            "name = \"{name}\"\nversion = \"{version}\"\ndescription = \"Checksums.\"\n\
             author = \"FittyAr\"\nlanguages = [\"en\", \"es\"]\nmin_pairee = \"0.14.0\"\n"
        ))
        .unwrap()
    }

    /// A new plugin adds only its entry, at the end: the rest of the file
    /// (header keys, order, formatting) is kept byte for byte, and packaging
    /// again gives the same file.
    #[test]
    fn a_new_entry_is_appended_and_nothing_else_changes() {
        let text = index_with_entry(PUBLISHED_INDEX, &manifest("hash-check", "1.0.0")).unwrap();
        let added = text
            .strip_prefix(PUBLISHED_INDEX)
            .expect("the old text is kept");
        assert_eq!(
            added,
            "\n[plugins.hash-check]\nname = \"hash-check\"\nversion = \"1.0.0\"\n\
             description = \"Checksums.\"\nauthor = \"FittyAr\"\n\
             languages = [\"en\", \"es\"]\nmin_pairee = \"0.14.0\"\n"
        );
        let again = index_with_entry(&text, &manifest("hash-check", "1.0.0")).unwrap();
        assert_eq!(again, text, "stable from one run to the next");
        let index: crate::plugin::updater::RegistryIndex = toml::from_str(&text).unwrap();
        assert_eq!(index.plugins.len(), 4);
    }

    /// A new version of a listed plugin changes only its own lines, where
    /// they are.
    #[test]
    fn an_existing_entry_is_updated_in_place() {
        let mut updated = manifest("disk-usage", "1.2.1");
        updated.description = Some("Disk usage.".into());
        updated.min_pairee = Some("0.11.0".into());
        let text = index_with_entry(PUBLISHED_INDEX, &updated).unwrap();
        assert_eq!(
            text,
            PUBLISHED_INDEX.replace(
                "name = \"disk-usage\"\nversion = \"1.2.0\"",
                "name = \"disk-usage\"\nversion = \"1.2.1\""
            )
        );
    }

    #[test]
    fn a_missing_index_gets_the_plugins_table() {
        let dir = tempfile::tempdir().unwrap();
        let index_path = dir.path().join("registry").join("index.toml");
        update_index(&index_path, &manifest("demo", "1.0.0")).unwrap();
        let text = std::fs::read_to_string(&index_path).unwrap();
        assert!(text.starts_with("[plugins.demo]\n"), "{text}");
        let index: crate::plugin::updater::RegistryIndex = toml::from_str(&text).unwrap();
        assert_eq!(index.plugins["demo"].version, "1.0.0");
    }
}

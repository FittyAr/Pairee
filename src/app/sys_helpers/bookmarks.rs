use std::collections::BTreeMap;

/// What `usermenu.toml` asks for: its `[commands]` (key → command line)
/// and whether the built-in entries are listed with them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserMenuConfig {
    pub commands: BTreeMap<String, String>,
    /// `show_defaults = false` (top level) hides the built-in entries.
    pub show_defaults: bool,
}

impl UserMenuConfig {
    /// Parses the text of `usermenu.toml`; what cannot be read is left out.
    pub fn parse(content: &str) -> Self {
        let value = toml::from_str::<toml::Value>(content).ok();
        let commands = value
            .as_ref()
            .and_then(|v| v.get("commands"))
            .and_then(|v| v.as_table())
            .map(|table| {
                table
                    .iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        let show_defaults = value
            .as_ref()
            .and_then(|v| v.get("show_defaults"))
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        Self {
            commands,
            show_defaults,
        }
    }
}

/// Reads `usermenu.toml` from the configuration folder (none: no commands,
/// built-in entries shown).
pub fn load_user_menu() -> UserMenuConfig {
    let path = crate::config::paths::get_config_dir().join("usermenu.toml");
    UserMenuConfig::parse(&std::fs::read_to_string(path).unwrap_or_default())
}

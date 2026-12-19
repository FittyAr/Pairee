use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginConfig {
    pub name: String,
    #[serde(default)]
    pub trusted: bool,
    /// Disabled plugins are not loaded (no code runs, no hooks fire).
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

impl PluginConfig {
    /// Settings of a plugin the user has not configured yet.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            trusted: false,
            enabled: true,
        }
    }
}

fn enabled_by_default() -> bool {
    true
}

/// `[security]` of `config.toml`: credential storage and how plugin
/// registry downloads are authenticated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct SecuritySettings {
    /// Keep connection passwords in `config.toml` (plain text) when the
    /// system keyring is unavailable. Off: such passwords are not saved.
    /// Older releases called it `ssh_passwords_in_config`.
    #[serde(default, alias = "ssh_passwords_in_config")]
    pub passwords_in_config: bool,
    /// minisign public key the plugin registry is checked with (empty =
    /// the key pinned in Pairee).
    #[serde(default)]
    pub registry_public_key: String,
    /// Refuse plugin registry files that have no signature (on by default).
    /// The official registry is declared signed in the binary
    /// (`plugin::updater::trust::REGISTRY_SIGNED`), so this applies from the
    /// first fetch; for a registry not declared signed it applies once this
    /// installation has verified a signed file. Off: always only warn.
    #[serde(default = "enabled_by_default")]
    pub registry_require_signature: bool,
    /// Oldest signed registry index (and blocklist) accepted, in days since
    /// it was signed: an older one means a frozen registry or mirror. `0`
    /// accepts any age (the anti-rollback check still applies).
    #[serde(default = "default_registry_max_age_days")]
    pub registry_max_age_days: u32,
}

/// Default of [`SecuritySettings::registry_max_age_days`]. The registry is
/// re-signed on every change and by a weekly refresh (see
/// `docs/technical/plugin-registry-spec.md`), so this leaves margin.
pub const DEFAULT_REGISTRY_MAX_AGE_DAYS: u32 = 30;

fn default_registry_max_age_days() -> u32 {
    DEFAULT_REGISTRY_MAX_AGE_DAYS
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            passwords_in_config: false,
            registry_public_key: String::new(),
            registry_require_signature: true,
            registry_max_age_days: DEFAULT_REGISTRY_MAX_AGE_DAYS,
        }
    }
}

/// How the built-in editor treats tab characters (`editor_expand_tabs`).
///
/// Stored with the labels older releases wrote to `config.toml`; any other
/// value falls back to [`TabExpansion::Keep`] instead of failing the load.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
pub enum TabExpansion {
    /// Tab inserts spaces up to the next tab stop; existing tabs are kept.
    #[serde(rename = "Expand newly entered tabs to spaces")]
    NewTabs,
    /// Like `NewTabs`, and tabs in the file are converted when it is opened.
    #[serde(rename = "Convert all tabs to spaces")]
    ConvertAll,
    /// Tab inserts a tab character; existing tabs are kept. Must stay the
    /// last variant: `other` makes it the fallback for unknown values.
    #[default]
    #[serde(rename = "Do not expand tabs", other)]
    Keep,
}

impl TabExpansion {
    /// Next option in the configuration dialog cycle.
    pub fn next(self) -> Self {
        match self {
            Self::Keep => Self::NewTabs,
            Self::NewTabs => Self::ConvertAll,
            Self::ConvertAll => Self::Keep,
        }
    }

    /// Translation key of the option label.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Keep => "ed_expand_tabs_keep",
            Self::NewTabs => "ed_expand_tabs_new",
            Self::ConvertAll => "ed_expand_tabs_all",
        }
    }

    /// `true` when the Tab key inserts spaces.
    pub fn inserts_spaces(self) -> bool {
        self != Self::Keep
    }
}

/// When Pairee captures the mouse (`mouse`).
///
/// Also reads the boolean `mouse_support` written by older releases:
/// `true` → [`MouseMode::Auto`], `false` → [`MouseMode::Off`].
#[derive(Debug, Clone, Copy, Serialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MouseMode {
    /// Capture when the terminal reports mouse events.
    #[default]
    Auto,
    /// Always capture, even where detection says the terminal cannot.
    On,
    /// Never capture: the terminal keeps its native text selection.
    Off,
}

impl<'de> Deserialize<'de> for MouseMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Flag(bool),
            Name(String),
        }
        Ok(match Raw::deserialize(deserializer)? {
            Raw::Flag(true) => Self::Auto,
            Raw::Flag(false) => Self::Off,
            Raw::Name(name) => match name.to_ascii_lowercase().as_str() {
                "on" => Self::On,
                "off" => Self::Off,
                _ => Self::Auto,
            },
        })
    }
}

impl MouseMode {
    /// Next option in the configuration dialog cycle.
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::On,
            Self::On => Self::Off,
            Self::Off => Self::Auto,
        }
    }

    /// Translation key of the option label.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Auto => "int_mouse_auto",
            Self::On => "int_mouse_on",
            Self::Off => "int_mouse_off",
        }
    }

    /// Whether to capture, given what detection found about the terminal.
    pub fn wants_capture(self, terminal_reports_mouse: bool) -> bool {
        match self {
            Self::Auto => terminal_reports_mouse,
            Self::On => true,
            Self::Off => false,
        }
    }
}

/// What a right click on a panel row does (`mouse_right_click`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RightClick {
    /// Tags the entry, and dragging tags a range.
    #[default]
    Mark,
    /// Opens the context menu.
    #[serde(other)]
    Menu,
}

impl RightClick {
    pub fn next(self) -> Self {
        match self {
            Self::Mark => Self::Menu,
            Self::Menu => Self::Mark,
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Mark => "int_right_click_mark",
            Self::Menu => "int_right_click_menu",
        }
    }
}

/// The folder a panel shows when Pairee starts (`left_start_folder`,
/// `right_start_folder`). Folders given on the command line always win.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StartFolder {
    /// The user's home folder.
    Home,
    /// The folder Pairee was started from.
    Launch,
    /// Where the panel was when Pairee last closed (home the first time).
    #[serde(other)]
    Last,
}

impl StartFolder {
    pub fn next(self) -> Self {
        match self {
            Self::Home => Self::Launch,
            Self::Launch => Self::Last,
            Self::Last => Self::Home,
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Home => "int_start_folder_home",
            Self::Launch => "int_start_folder_launch",
            Self::Last => "int_start_folder_last",
        }
    }
}

/// How many colors the terminal draws (`color_depth`). Theme colors given
/// as `#RRGGBB` are drawn exactly with `truecolor`, and as the nearest of
/// the 256 or 16 terminal colors otherwise; `auto` asks the terminal.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ColorDepth {
    TrueColor,
    Ansi256,
    Ansi16,
    /// Unknown values read as `auto`.
    #[default]
    #[serde(other)]
    Auto,
}

impl ColorDepth {
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::TrueColor,
            Self::TrueColor => Self::Ansi256,
            Self::Ansi256 => Self::Ansi16,
            Self::Ansi16 => Self::Auto,
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Auto => "col_depth_auto",
            Self::TrueColor => "col_depth_truecolor",
            Self::Ansi256 => "col_depth_256",
            Self::Ansi16 => "col_depth_16",
        }
    }
}

/// Default of `left_start_folder`.
pub fn default_left_start_folder() -> StartFolder {
    StartFolder::Home
}

/// Default of `right_start_folder`.
pub fn default_right_start_folder() -> StartFolder {
    StartFolder::Last
}

/// Narrowest share of the screen a panel keeps when the split moves (%).
pub const PANEL_SPLIT_MIN: u16 = 15;

/// Width of the left panel in percent of the screen (`panel_split`).
pub fn default_panel_split() -> u16 {
    50
}

/// `split` kept within [`PANEL_SPLIT_MIN`] of either edge.
pub fn clamp_panel_split(split: u16) -> u16 {
    split.clamp(PANEL_SPLIT_MIN, 100 - PANEL_SPLIT_MIN)
}

/// Longest pause between the clicks of a double click (`mouse_double_click_ms`).
pub fn default_double_click_ms() -> u32 {
    400
}

pub fn default_true() -> bool {
    true
}

/// Largest file (KiB) highlighted by default: 2 MiB.
pub fn default_syntax_highlighting_max_kb() -> u32 {
    2048
}

/// Encoding used by the viewer when automatic detection is off.
pub fn default_viewer_codepage() -> String {
    encoding_rs::UTF_8.name().to_string()
}

/// Seconds between folder checks when a panel folder is polled.
pub fn default_auto_refresh_poll_secs() -> u32 {
    3
}

/// Seconds between checks of an SFTP panel folder (network round trips).
pub fn default_auto_refresh_ssh_poll_secs() -> u32 {
    30
}

pub fn default_ssh_timeout_secs() -> u64 {
    crate::fs::ssh::DEFAULT_SSH_TIMEOUT_SECS
}

pub fn default_compare_mtime_tolerance_secs() -> u64 {
    crate::fs::compare::DEFAULT_MTIME_TOLERANCE_SECS
}

/// Output lines a terminal screen keeps (older lines are dropped).
pub fn default_terminal_scrollback_lines() -> u32 {
    10_000
}

pub fn default_git_log_limit() -> u32 {
    100
}

/// Where the Developer Tools create and look for plugins under
/// development: `<config>/plugins-dev`, beside the plugins folder and never
/// it (a plugin there would be its own installed copy, and *Install
/// locally* could not copy it anywhere).
pub fn default_plugins_dev_dir() -> String {
    crate::config::paths::get_config_dir()
        .join("plugins-dev")
        .to_string_lossy()
        .into_owned()
}

/// A development folder saved as the plugins folder itself (the default of
/// earlier releases, written to every `config.toml`) moves to
/// [`default_plugins_dev_dir`]. The active development plugin, when it is
/// named relative to that folder, keeps pointing at the same place.
pub fn upgrade_plugins_dev_dir(settings: &mut super::Settings) {
    let plugins = crate::config::paths::get_config_dir().join("plugins");
    if std::path::Path::new(&settings.plugins_dev_dir) != plugins {
        return;
    }
    if let Some(active) = settings.active_dev_plugin.as_mut()
        && std::path::Path::new(active.as_str()).is_relative()
    {
        *active = plugins.join(active.as_str()).to_string_lossy().into_owned();
    }
    settings.plugins_dev_dir = default_plugins_dev_dir();
}

pub fn default_transfer_hash() -> String {
    "blake3".to_string()
}
pub fn default_transfer_buffer() -> u32 {
    1024 * 1024
}
pub fn default_transfer_max_retries() -> u32 {
    3
}
pub fn default_transfer_conflict() -> String {
    "ask".to_string()
}
pub fn default_transfer_report_format() -> String {
    "html".to_string()
}

use crate::app::state::{PanelViewMode, SortField};
use serde::{Deserialize, Serialize};

mod confirmations;
mod connection;
mod defaults;
mod git_view;
#[cfg(test)]
mod tests;
mod transfer;
pub mod types;

pub use confirmations::ConfirmationSettings;
pub use connection::{Connection, RemoteKind};
pub use git_view::GitViewSettings;
pub use transfer::TransferSettings;
pub use types::{
    MouseMode, PluginConfig, RightClick, SecuritySettings, StartFolder, TabExpansion,
    clamp_panel_split, default_auto_refresh_poll_secs, default_auto_refresh_ssh_poll_secs,
    default_compare_mtime_tolerance_secs, default_double_click_ms, default_git_log_limit,
    default_left_start_folder, default_panel_split, default_plugins_dev_dir,
    default_right_start_folder, default_ssh_timeout_secs, default_syntax_highlighting_max_kb,
    default_terminal_scrollback_lines, default_true, default_viewer_codepage,
    upgrade_plugins_dev_dir,
};

/// Keys older releases wrote under another name, still read through a
/// serde `alias`: `(table, old name, new name)`, `None` for the top level.
/// A file holding both names of one would not load (`duplicate field`).
const RENAMED_KEYS: &[(Option<&str>, &str, &str)] = &[
    (None, "ssh_presets", "connections"),
    (None, "mouse_support", "mouse"),
    (
        Some("security"),
        "ssh_passwords_in_config",
        "passwords_in_config",
    ),
];

/// Gives each renamed key of a `config.toml` document its new name: the
/// old one is dropped when the new one is there too, renamed otherwise.
/// Returns whether a key held both names. Releases up to 0.14 kept an old
/// name found on disk when saving the new one next to it, and the new one
/// is what they kept up to date.
pub fn rename_old_keys(doc: &mut toml::Table) -> bool {
    let mut both = false;
    for &(table, old, new) in RENAMED_KEYS {
        let table = match table {
            None => Some(&mut *doc),
            Some(name) => doc.get_mut(name).and_then(toml::Value::as_table_mut),
        };
        let Some(table) = table else { continue };
        let Some(value) = table.remove(old) else {
            continue;
        };
        if table.contains_key(new) {
            both = true;
        } else {
            table.insert(new.to_owned(), value);
        }
    }
    both
}

impl Settings {
    /// The start folder setting of `side`.
    pub fn start_folder(&self, side: crate::app::state::ActivePanel) -> StartFolder {
        match side {
            crate::app::state::ActivePanel::Left => self.left_start_folder,
            crate::app::state::ActivePanel::Right => self.right_start_folder,
        }
    }

    /// Whether the folders of the last run are needed at startup: to
    /// restore the session, or a side that opens where it was left.
    pub fn uses_saved_session(&self) -> bool {
        self.restore_session
            || self.left_start_folder == StartFolder::Last
            || self.right_start_folder == StartFolder::Last
    }
}

/// User settings stored in `config.toml`.
///
/// Unknown keys are ignored when reading, so `config.toml` files written by
/// older releases (which stored options that were removed because they had no
/// effect, e.g. `default_editor` or `viewer_command`) still load. Missing
/// keys take their default, so a file without one option (an older release,
/// a hand edit) keeps every other option.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Whether to display hidden files/directories (starting with `.`)
    pub show_hidden: bool,
    /// Global Secure Mode boundary
    pub secure_mode: bool,
    /// When to capture the mouse (`auto` / `on` / `off`). Older files
    /// stored the boolean `mouse_support`.
    #[serde(default, alias = "mouse_support")]
    pub mouse: MouseMode,
    /// Longest pause between the clicks of a double click, in milliseconds.
    #[serde(default = "default_double_click_ms")]
    pub mouse_double_click_ms: u32,
    /// What a right click on a panel row does.
    #[serde(default)]
    pub mouse_right_click: RightClick,
    /// False only on a freshly created config. Existing files without the
    /// field deserialize as `true` so upgrades skip the first-run dialog.
    #[serde(default = "default_true")]
    pub onboarding_completed: bool,
    /// The name of the active theme
    pub theme: String,

    // ── Panel view defaults ──────────────────────────────────────────────────
    /// Default view mode applied when the app starts
    pub panel_view_mode: PanelViewMode,
    /// Default sort field
    pub sort_field: SortField,
    /// Sort in reverse order by default
    pub sort_reverse: bool,
    /// Show full long file names by default (true) or truncate (false)
    pub show_long_names: bool,

    // ── Panel visibility defaults ────────────────────────────────────────────
    pub left_panel_visible: bool,
    pub right_panel_visible: bool,
    /// Width of the left panel in percent when both show (drag the border
    /// between them, or `panel_split_*` actions).
    #[serde(default = "default_panel_split")]
    pub panel_split: u16,

    // ── Confirmations ────────────────────────────────────────────────────────
    pub confirmations: ConfirmationSettings,

    // ── System settings (dialog tab 0) ───────────────────────────────────────
    pub delete_to_recycle_bin: bool,
    pub save_commands_history: bool,
    pub save_folders_history: bool,
    pub save_view_and_edit_history: bool,
    pub use_windows_registered_types: bool,
    pub automatic_update_env_variables: bool,
    pub req_admin_modification: bool,
    pub req_admin_reading: bool,
    pub sorting_collation: String,
    pub treat_digits_as_numbers: bool,
    pub case_sensitive_sort: bool,
    pub auto_save_setup: bool,

    // ── Panel settings (dialog tab 1) ────────────────────────────────────────
    pub highlight_files: bool,
    pub select_folders: bool,
    pub sort_folder_names_by_extension: bool,
    /// Choosing the sort mode a panel already uses again (`Ctrl+F3`...,
    /// *Sort by* menu) reverses its order instead of doing nothing.
    pub allow_reverse_sort: bool,
    pub disable_panel_update_object_count: u32,
    /// Reread panels when their folder changes on disk (watch or poll).
    #[serde(default = "default_true")]
    pub auto_refresh: bool,
    /// Poll interval for folders that cannot be watched (network shares,
    /// folders above `disable_panel_update_object_count`).
    #[serde(default = "default_auto_refresh_poll_secs")]
    pub auto_refresh_poll_secs: u32,
    /// Also poll the folders of SFTP panels (one `stat` + `readdir` per
    /// interval on the shared connection).
    #[serde(default)]
    pub auto_refresh_ssh: bool,
    /// Seconds between checks of an SFTP folder.
    #[serde(default = "default_auto_refresh_ssh_poll_secs")]
    pub auto_refresh_ssh_poll_secs: u32,
    pub show_column_titles: bool,
    pub show_status_line: bool,
    pub show_files_total_information: bool,
    pub show_free_size: bool,
    pub show_scrollbar: bool,
    pub show_sort_mode_letter: bool,
    pub show_dotdot_in_root_folders: bool,
    /// Show the tab bar above a panel even when it has a single tab.
    #[serde(default)]
    pub always_show_tab_bar: bool,

    // ── Interface settings (dialog tab 2) ────────────────────────────────────
    pub interface_clock: bool,
    pub interface_show_key_bar: bool,
    pub interface_always_show_menu_bar: bool,
    pub auto_drop_menu: bool,
    pub enable_yazi_workflow: bool,
    /// Reopen the last session's tabs, layout and focused side at startup.
    #[serde(default = "default_true")]
    pub restore_session: bool,
    /// Folder the left panel opens at startup.
    #[serde(default = "default_left_start_folder")]
    pub left_start_folder: StartFolder,
    /// Folder the right panel opens at startup.
    #[serde(default = "default_right_start_folder")]
    pub right_start_folder: StartFolder,

    // ── Language & plugins settings (dialog tab 4) ───────────────────────────
    pub language: String,
    pub plugins_developer_mode: bool,
    #[serde(default = "default_plugins_dev_dir")]
    pub plugins_dev_dir: String,

    // ── Editor & viewer settings (dialog tab 5) ──────────────────────────────
    /// When `true`, pressing Enter on a file runs its file association
    /// command (e.g. `xdg-open %f`). When `false` (default), Enter opens the
    /// file in Pairee's native viewer for text, image, and binary files alike.
    /// Editing (F4) always uses the built-in editor.
    #[serde(default)]
    pub enter_use_external: bool,
    pub editor_expand_tabs: TabExpansion,
    pub editor_auto_indent: bool,
    pub editor_cursor_at_end: bool,
    pub editor_tab_size: u32,
    pub editor_show_line_numbers: bool,
    pub editor_lock_editing_readonly: bool,
    pub editor_warn_opening_readonly: bool,
    /// A file made with *New file* (`Shift+F4`) opens in the editor.
    #[serde(default = "default_true")]
    pub editor_open_new_files: bool,
    /// Color code by language in the editor and the viewer.
    #[serde(default = "default_true")]
    pub syntax_highlighting: bool,
    /// Files larger than this (KiB) open without syntax highlighting.
    #[serde(default = "default_syntax_highlighting_max_kb")]
    pub syntax_highlighting_max_kb: u32,
    pub viewer_use_external: bool,
    pub viewer_tab_size: u32,
    pub viewer_show_scrollbar: bool,
    /// Detect the encoding of viewed files (byte-order mark, UTF-16, legacy
    /// code pages); when off, `viewer_default_codepage` is used.
    #[serde(default = "default_true")]
    pub viewer_autodetect_codepage: bool,
    /// Encoding name or label used when detection is off (e.g. `windows-1252`).
    #[serde(default = "default_viewer_codepage")]
    pub viewer_default_codepage: String,
    /// Output lines each terminal screen (`command &`) keeps.
    #[serde(default = "default_terminal_scrollback_lines")]
    pub terminal_scrollback_lines: u32,

    // ── Colors settings (dialog tab 6) ───────────────────────────────────────
    pub highlight_rules: Vec<crate::ui::highlight::HighlightRule>,

    /// Saved remote connections (`[[ssh_presets]]` in older releases).
    #[serde(default, alias = "ssh_presets")]
    pub connections: Vec<Connection>,

    // ── Git Integration settings ────────────────────────────────────────
    /// Whether the Git panel feature is enabled
    #[serde(default = "default_true")]
    pub git_enabled: bool,
    /// SSH/SFTP connect UI and actions
    #[serde(default = "default_true")]
    pub ssh_enabled: bool,
    /// Timeout in seconds for blocking SSH/SFTP calls (0 = no limit)
    #[serde(default = "default_ssh_timeout_secs")]
    pub ssh_timeout_secs: u64,
    /// Largest modification-time difference (seconds) that folder compare
    /// and synchronize still treat as equal (2 = FAT granularity)
    #[serde(default = "default_compare_mtime_tolerance_secs")]
    pub compare_mtime_tolerance_secs: u64,
    /// Folder compare tags the differences in the right panel too (what
    /// exists only there, and what differs), not only in the left one.
    #[serde(default = "default_true")]
    pub compare_mark_both_panels: bool,
    /// Mark named pipes (`|`), sockets (`=`) and devices (`#`) before
    /// their names, as `ls -F` does.
    #[serde(default = "default_true")]
    pub special_file_marks: bool,
    /// File information (Ctrl+L) takes the place of the passive panel, as
    /// in Far, instead of opening a window.
    #[serde(default = "default_true")]
    pub info_in_passive_panel: bool,
    /// With both panels hidden (`Ctrl+O`), show what the last command
    /// printed, as Far's user screen.
    #[serde(default = "default_true")]
    pub show_last_output: bool,
    /// Load and run Lua plugins
    #[serde(default = "default_true")]
    pub plugins_enabled: bool,
    /// Decode images in the F3 viewer and quick view
    #[serde(default = "default_true")]
    pub image_preview_enabled: bool,
    /// Author name for commits (empty = read from git config)
    #[serde(default)]
    pub git_author_name: String,
    /// Author email for commits (empty = read from git config)
    #[serde(default)]
    pub git_author_email: String,
    /// Maximum number of commits to load in the log view
    #[serde(default = "default_git_log_limit")]
    pub git_log_limit: u32,
    /// Log and commit view options, stored as flat `git_*` keys.
    #[serde(flatten)]
    pub git_view: GitViewSettings,

    // ── Auto-update settings ────────────────────────────────────────────────
    /// Whether Pairee should check GitHub Releases for updates on startup
    #[serde(default = "default_true")]
    pub auto_update_check: bool,
    /// If set, Pairee will not notify the user about this specific version tag
    #[serde(default)]
    pub dismissed_update_version: Option<String>,

    // ── Diagnostics (opt-in, see `crate::telemetry`) ────────────────────────
    /// The first-start question about diagnostics was answered.
    #[serde(default)]
    pub telemetry_asked: bool,
    /// Send error reports (panics, and where Pairee's own code logged an error).
    #[serde(default)]
    pub telemetry_crash_reports: bool,
    /// Send one anonymous ping a day (version, system kind, language, keymap).
    #[serde(default)]
    pub telemetry_usage_stats: bool,

    // ── Plugins settings ────────────────────────────────────────────────────
    #[serde(default)]
    pub plugins: std::collections::HashMap<String, PluginConfig>,
    #[serde(default)]
    pub plugin_settings:
        std::collections::HashMap<String, std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub active_dev_plugin: Option<String>,
    /// `[security]`: credential storage and registry signatures.
    #[serde(default)]
    pub security: SecuritySettings,

    /// Transfer engine defaults, stored as flat `transfer_*` keys.
    #[serde(flatten)]
    pub transfer: TransferSettings,
}

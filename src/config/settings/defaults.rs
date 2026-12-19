use super::{
    ConfirmationSettings, MouseMode, RightClick, Settings, TabExpansion,
    default_auto_refresh_poll_secs, default_auto_refresh_ssh_poll_secs, default_double_click_ms,
    default_panel_split, default_plugins_dev_dir, default_ssh_timeout_secs,
};
use crate::app::state::{PanelViewMode, SortField};

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_hidden: false,
            secure_mode: false,
            mouse: MouseMode::Auto,
            mouse_double_click_ms: default_double_click_ms(),
            mouse_right_click: RightClick::Mark,
            onboarding_completed: false,
            theme: "slate".to_string(),
            panel_view_mode: PanelViewMode::default(),
            sort_field: SortField::default(),
            sort_reverse: false,
            show_long_names: true,
            left_panel_visible: true,
            right_panel_visible: true,
            panel_split: default_panel_split(),
            confirmations: ConfirmationSettings::default(),

            // Tab 0
            delete_to_recycle_bin: true,
            save_commands_history: true,
            save_folders_history: true,
            save_view_and_edit_history: true,
            use_windows_registered_types: false,
            automatic_update_env_variables: false,
            req_admin_modification: false,
            req_admin_reading: false,
            sorting_collation: "linguistic".to_string(),
            treat_digits_as_numbers: true,
            case_sensitive_sort: false,
            auto_save_setup: false,

            // Tab 1
            highlight_files: true,
            select_folders: true,
            sort_folder_names_by_extension: false,
            allow_reverse_sort: false,
            disable_panel_update_object_count: 0,
            auto_refresh: true,
            auto_refresh_poll_secs: default_auto_refresh_poll_secs(),
            auto_refresh_ssh: false,
            auto_refresh_ssh_poll_secs: default_auto_refresh_ssh_poll_secs(),
            show_column_titles: true,
            show_status_line: true,
            show_files_total_information: true,
            show_free_size: false,
            show_scrollbar: false,
            show_sort_mode_letter: true,
            show_dotdot_in_root_folders: false,
            always_show_tab_bar: false,

            // Tab 2
            interface_clock: true,
            interface_show_key_bar: true,
            interface_always_show_menu_bar: false,
            auto_drop_menu: false,
            enable_yazi_workflow: false,
            restore_session: true,
            left_start_folder: super::default_left_start_folder(),
            right_start_folder: super::default_right_start_folder(),

            // Tab 4
            language: "English".to_string(),
            plugins_developer_mode: false,
            plugins_dev_dir: default_plugins_dev_dir(),

            // Tab 5
            enter_use_external: false,
            editor_expand_tabs: TabExpansion::Keep,
            editor_auto_indent: false,
            editor_cursor_at_end: false,
            editor_tab_size: 8,
            editor_show_line_numbers: true,
            editor_lock_editing_readonly: false,
            editor_warn_opening_readonly: false,
            editor_open_new_files: true,
            syntax_highlighting: true,
            syntax_highlighting_max_kb: super::default_syntax_highlighting_max_kb(),
            viewer_use_external: false,
            viewer_tab_size: 8,
            viewer_show_scrollbar: false,
            viewer_autodetect_codepage: true,
            viewer_default_codepage: super::default_viewer_codepage(),
            terminal_scrollback_lines: super::default_terminal_scrollback_lines(),

            // Tab 6
            highlight_rules: crate::ui::highlight::default_highlight_rules(),
            connections: Vec::new(),

            // Git integration
            git_enabled: true,
            ssh_enabled: true,
            ssh_timeout_secs: default_ssh_timeout_secs(),
            compare_mtime_tolerance_secs: crate::fs::compare::DEFAULT_MTIME_TOLERANCE_SECS,
            compare_mark_both_panels: true,
            special_file_marks: true,
            info_in_passive_panel: true,
            show_last_output: true,
            plugins_enabled: true,
            image_preview_enabled: true,
            git_author_name: String::new(),
            git_author_email: String::new(),
            git_log_limit: 100,

            // Update
            auto_update_check: true,
            telemetry_asked: false,
            telemetry_crash_reports: false,
            telemetry_usage_stats: false,
            dismissed_update_version: None,

            // Plugins
            plugins: std::collections::HashMap::new(),
            plugin_settings: std::collections::HashMap::new(),
            active_dev_plugin: None,
            security: Default::default(),

            transfer: super::TransferSettings::default(),
        }
    }
}

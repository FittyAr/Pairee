use super::types::{MenuBuilder, MenuItemData};
use crate::config::settings::Settings;
use crate::keybindings::{Action, KeybindingResolver};

pub fn get_items(resolver: &KeybindingResolver, settings: &Settings) -> Vec<MenuItemData> {
    let menu = MenuBuilder::new(resolver)
        .actions(&[
            ("menu_find_file", Action::FindFile),
            ("menu_history", Action::CommandHistory),
            ("menu_video_mode", Action::VideoMode),
            ("menu_tree_view", Action::TreeView),
            ("menu_file_view_hist", Action::FileViewHistory),
            ("menu_folders_hist", Action::FoldersHistory),
        ])
        .separator()
        .actions(&[
            ("menu_swap_panels", Action::SwapPanels),
            ("menu_panels_on_off", Action::ToggleBothPanels),
            ("menu_compare_folders", Action::CompareFolder),
            ("menu_sync_dirs", Action::SyncDirs),
            ("menu_folder_sizes", Action::CalculateFolderSizes),
            ("menu_disk_usage", Action::DiskUsage),
            ("menu_find_duplicates", Action::FindDuplicates),
            ("menu_compare_files", Action::CompareFiles),
            ("menu_branch_view", Action::BranchView),
            ("menu_folder_jump", Action::FolderJump),
        ])
        .separator()
        .actions(&[
            ("menu_user_menu", Action::UserMenu),
            ("menu_edit_user_menu", Action::EditUserMenu),
            ("menu_file_associations", Action::FileAssociations),
            ("menu_folder_shortcuts", Action::FolderShortcutsConfig),
            ("menu_hotlist", Action::Hotlist),
            ("menu_file_panel_filter", Action::FilePanelFilter),
        ])
        .separator()
        .actions(&[
            ("menu_screens_list", Action::ScreensList),
            ("menu_task_list", Action::TaskList),
        ])
        .plain("menu_hotplug_devices", "", None);
    if settings.plugins_developer_mode {
        menu.separator()
            .action(("menu_install_dev_plugin", Action::InstallDevPlugin))
            .build()
    } else {
        menu.build()
    }
}

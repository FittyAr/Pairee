use super::types::{MenuBuilder, MenuItemData};
use crate::config::localization::t;
use crate::config::settings::Settings;
use crate::fs::journal::{Direction, Journal};
use crate::keybindings::{Action, KeybindingResolver};

pub fn get_items(
    journal: &Journal,
    resolver: &KeybindingResolver,
    settings: &Settings,
) -> Vec<MenuItemData> {
    MenuBuilder::new(resolver)
        .actions(&[
            ("menu_view", Action::View),
            ("menu_view_alt", Action::ViewAlt),
            ("menu_edit", Action::Edit),
            ("menu_copy", Action::Copy),
            ("menu_copy_path", Action::CopyPath),
            ("menu_print", Action::PrintFile),
            ("menu_rename_move", Action::Move),
            ("menu_rename", Action::Rename),
            ("menu_multi_rename", Action::MultiRename),
            ("menu_link", Action::CreateLink),
            ("menu_make_folder", Action::MkDir),
            ("menu_delete", Action::Delete),
            ("menu_wipe", Action::WipeFile),
        ])
        .separator()
        .labeled(journal_label(journal, Direction::Undo), Action::UndoFileOp)
        .labeled(journal_label(journal, Direction::Redo), Action::RedoFileOp)
        .separator()
        .actions(&[
            ("menu_add_to_archive", Action::CompressFiles),
            ("menu_extract_files", Action::ExtractArchive),
            ("menu_archive_commands", Action::ArchiveCommands),
        ])
        .separator()
        .actions(&[
            ("menu_file_attributes", Action::FileAttributes),
            ("menu_apply_command", Action::ApplyCommand),
            ("menu_describe_files", Action::DescribeFile),
        ])
        .separator()
        .actions(&[
            ("menu_select_group", Action::SelectGroup),
            ("menu_unselect_group", Action::UnselectGroup),
            ("menu_invert_selection", Action::InvertSelection),
            ("menu_restore_selection", Action::RestoreSelection),
        ])
        .separator()
        .actions_if(
            settings.plugins_enabled,
            &[("menu_plugin_commands", Action::PluginMenu)],
        )
        .action(("menu_exit", Action::Quit))
        .build()
}

/// "Undo: Move «a.txt»", or just "Undo" when the journal is empty.
pub fn journal_label(journal: &Journal, direction: Direction) -> String {
    let (plain, with_op) = match direction {
        Direction::Undo => ("menu_undo", "menu_undo_op"),
        Direction::Redo => ("menu_redo", "menu_redo_op"),
    };
    match journal.peek(direction) {
        Some(entry) => t(with_op).replacen("{}", &entry.label_for(direction), 1),
        None => t(plain),
    }
}

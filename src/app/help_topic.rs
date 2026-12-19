//! Which help page (and which part of it) `F1` opens for what is on
//! screen: the viewer, the editor, a terminal screen or the dialog on top.
//! The parts are marked in the pages with `<!-- help:name -->` before a
//! heading (the same marks in every language).

use crate::app::state::{AppState, PopupType, Screen};

/// A help page (its file name without `.md`) and a mark in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpTopic {
    pub page: &'static str,
    pub anchor: Option<&'static str>,
}

const fn at(page: &'static str, anchor: &'static str) -> HelpTopic {
    HelpTopic {
        page,
        anchor: Some(anchor),
    }
}

const fn page(page: &'static str) -> HelpTopic {
    HelpTopic { page, anchor: None }
}

/// The topic for the top dialog, else the active screen; `None` on the
/// panels with nothing open (the help opens at its first page).
pub fn for_state(state: &AppState) -> Option<HelpTopic> {
    match state.dialogs.top() {
        Some(dialog) => for_dialog(dialog),
        None => for_screen(state.screens.active()),
    }
}

fn for_screen(screen: &Screen) -> Option<HelpTopic> {
    match screen {
        Screen::Panels => None,
        Screen::Viewer(_) => Some(at("features", "viewer")),
        Screen::Editor(_) => Some(at("features", "editor")),
        Screen::Terminal(_) => Some(at("features", "screens")),
    }
}

fn for_dialog(dialog: &PopupType) -> Option<HelpTopic> {
    use PopupType as P;
    Some(match dialog {
        P::TransferPrompt(_) | P::TransferPanel(_) | P::CopyMoveFilterPrompt(_) => {
            at("features", "copy")
        }
        P::MultiRename(_) => at("features", "multi-rename"),
        P::ConfirmDelete(_) | P::WipeConfirm(_) => at("features", "delete"),
        P::SearchPrompt(_) | P::SearchResults(_) => at("features", "search"),
        P::ViewerSearchPrompt(_) | P::ViewerEncoding(_) => at("features", "viewer"),
        P::EditorSearchPrompt(_)
        | P::EditorSaveAsPrompt(_)
        | P::EditorConfirmOverwrite(_)
        | P::ConfirmCloseEditor(_) => at("features", "editor"),
        P::DiskUsage(_)
        | P::CompareFoldersResult(_)
        | P::SyncDirs(_)
        | P::TaskListDialog(_)
        | P::TreeView(_)
        | P::FileCompareView(_)
        | P::FolderJump(_)
        | P::DupeOptionsPrompt(_)
        | P::DuplicatesView(_)
        | P::DriveSelect(_)
        | P::FileAssociationsDialog(_)
        | P::UserMenu(_) => at("features", "tools"),
        P::ScreensMenu(_) => at("features", "screens"),
        P::ConfigurationDialog(_) | P::ColorGroupsDialog(_) | P::FilesHighlightingDialog(_) => {
            page("configuration_details")
        }
        P::Shortcuts(_) => page("keyboard_shortcuts"),
        P::ConnectionPrompt(_) | P::CredentialPrompt(_) => page("ssh_sftp"),
        P::GitPanel(_)
        | P::GitProgress(_)
        | P::GitCommitPrompt(_)
        | P::GitConfirmCheckout(_)
        | P::GitDiffView(_)
        | P::GitNamePrompt(_)
        | P::GitConfirmAction(_)
        | P::GitRemoteManage(_)
        | P::GitRemoteAdd(_)
        | P::GitClonePrompt(_) => page("git_integration"),
        P::PluginMenu(_) | P::SelectDevPlugin(_) | P::PluginSettings(_) => page("plugins"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    /// Every mark a topic names is in the English and Spanish page.
    #[test]
    fn every_anchor_is_in_every_language() {
        let topics = [
            "viewer",
            "editor",
            "screens",
            "copy",
            "multi-rename",
            "delete",
            "search",
            "tools",
        ];
        for lang in ["en", "es"] {
            let path = format!("{}/help/{lang}/features.md", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(path).unwrap();
            for anchor in topics {
                assert!(
                    text.contains(&format!("<!-- help:{anchor} -->")),
                    "{lang}: {anchor}"
                );
            }
        }
    }
}

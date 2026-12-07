//! "Print file" (`print_file`, Alt+F5 in the Norton keys): the selected
//! files, or the one under the cursor, go to the default printer in the
//! background; the outcome is always reported.

use crate::app::state::{AppState, PopupType, VfsFollowUp};
use crate::app::sys_helpers::clipboard;
use crate::config::localization::t;
use std::path::PathBuf;

pub fn handle(state: &mut AppState) -> bool {
    let panel = state.get_active_panel();
    if !panel.source.is_local() {
        state
            .dialogs
            .replace(PopupType::error(t("print_local_only")));
        return true;
    }
    let files: Vec<PathBuf> = clipboard::paths_to_copy(panel)
        .into_iter()
        .filter(|path| path.is_file())
        .collect();
    if files.is_empty() {
        state.dialogs.replace(PopupType::error(t("print_no_files")));
        return true;
    }
    state.start_vfs_task(move || {
        crate::shell::print_files(&files)?;
        let names = clipboard::format_paths(&files);
        let message = t("print_sent").replace("{}", &names);
        let follow_up: VfsFollowUp =
            Box::new(move |state, _| state.dialogs.replace(PopupType::info(message)));
        Ok(follow_up)
    });
    true
}

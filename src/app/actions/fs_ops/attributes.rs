//! Attributes dialog (Ctrl+A): reads the entry through the panel source,
//! on the UI thread for local files and in the background otherwise.

use crate::app::state::popup::FileAttributesDialog;
use crate::app::state::{AppState, FileAttrsSnapshot, PopupType, VfsFollowUp};
use crate::config::localization::t;
use crate::fs::attrs::FileAttrs;
use crate::fs::vfs::PanelSource;
use std::io;

pub fn handle(state: &mut AppState) -> bool {
    let active = state.get_active_panel();
    let Some(entry) = active
        .entries
        .get(active.cursor_index)
        .filter(|e| e.name != "..")
    else {
        return true;
    };
    let path = entry.path.clone();
    let source = active.source.clone();
    let vfs = source.vfs();
    if source.is_local() {
        let read = vfs.attributes(&path);
        show(state, source, read);
    } else {
        state.start_vfs_task(move || {
            let read = vfs.attributes(&path);
            let follow_up: VfsFollowUp = Box::new(move |state, _| show(state, source, read));
            Ok(follow_up)
        });
    }
    true
}

/// Opens the dialog for `read`, or shows why the attributes are unknown.
fn show(state: &mut AppState, source: PanelSource, read: io::Result<FileAttrs>) {
    let popup = match read {
        Ok(attrs) => {
            // At least three digits, so the mode shown can be saved as is.
            let mode = crate::app::state::popup::attr_grid::mode_text(attrs.mode);
            PopupType::FileAttributesDialog(FileAttributesDialog {
                mode_input: mode.clone(),
                mode_was: mode,
                readonly_was: attrs.readonly,
                notice: None,
                focus: Default::default(),
                attrs: FileAttrsSnapshot {
                    source,
                    path: attrs.path,
                    readonly: attrs.readonly,
                    size: attrs.size,
                    modified: attrs.modified,
                    created: attrs.created,
                    accessed: attrs.accessed,
                    owner: attrs.owner,
                    group: attrs.group,
                    nlinks: attrs.nlinks,
                    has_mode: attrs.has_mode,
                },
            })
        }
        Err(e) => PopupType::error(format!("{} {}", t("error_read_attrs_failed"), e)),
    };
    state.dialogs.replace(popup);
}

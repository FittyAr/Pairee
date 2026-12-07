use crate::app::state::popup::CreateLinkPrompt;
use crate::app::state::{AppState, LinkKind, PopupType};
use crate::app::text_input::TextField;
use crate::config::localization::t;
use std::path::Path;

pub fn handle(state: &mut AppState) -> bool {
    let active = state.get_active_panel();
    if let Some(entry) = active.entries.get(active.cursor_index)
        && entry.name != ".."
    {
        state.dialogs.replace(CreateLinkPrompt {
            src: entry.path.clone(),
            dest_input: TextField::prefilled(entry.name.as_str()),
            kind: LinkKind::Symbolic,
        });
    }
    true
}

/// The error dialog of a link that could not be created.
pub fn failed_popup(error: &anyhow::Error) -> PopupType {
    PopupType::error(t("transfer_link_failed").replacen("{}", &error.to_string(), 1))
}

/// Creates a `kind` link at `dest` to `src` and journals it for undo.
pub fn make(state: &mut AppState, src: &Path, dest: &Path, kind: LinkKind) -> anyhow::Result<()> {
    crate::fs::create_link(src, dest, kind)?;
    state.journal.record(crate::fs::journal::FsCommand::Link {
        link: dest.to_path_buf(),
        target: src.to_path_buf(),
        kind,
    });
    Ok(())
}

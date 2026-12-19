use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::app::state::popup::CompressPrompt;
use crate::app::text_input::TextField;

pub fn handle(state: &mut AppState, _context: &mut AppContext) -> bool {
    let targets = state.get_active_panel().get_targeted_paths();
    if !targets.is_empty() {
        let default_name = default_name(&targets, &state.get_active_panel().current_path);
        // The archive is written with local tools: into the other panel's
        // folder when it is on the local disk, else beside the files.
        let passive = state.get_passive_panel();
        let dest_dir = if passive.source.is_local() {
            passive.current_path.clone()
        } else {
            state.get_active_panel().current_path.clone()
        };
        state.dialogs.replace(CompressPrompt {
            input: TextField::prefilled(default_name),
            targets,
            dest_dir,
        });
    }
    true
}

/// The archive name offered for `targets`: the name of a single folder, or
/// a single file's name without its extension; for several items, the name
/// of the folder that holds them.
fn default_name(targets: &[std::path::PathBuf], folder: &std::path::Path) -> String {
    let name = match targets {
        [one] if one.is_dir() => one.file_name(),
        [one] => one.file_stem(),
        _ => folder.file_name(),
    };
    name.map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| crate::config::localization::t("compress_default_name"))
}

#[cfg(test)]
mod tests {
    use super::default_name;
    use std::path::PathBuf;

    #[test]
    fn the_name_is_the_file_stem_or_the_folder_of_several() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("notes.txt");
        std::fs::write(&file, "x").unwrap();
        let sub = dir.path().join("photos.d");
        std::fs::create_dir(&sub).unwrap();
        let here = PathBuf::from("/work/project");
        assert_eq!(default_name(std::slice::from_ref(&file), &here), "notes");
        assert_eq!(default_name(std::slice::from_ref(&sub), &here), "photos.d");
        assert_eq!(default_name(&[file, sub], &here), "project");
    }
}

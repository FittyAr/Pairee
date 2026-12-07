//! Prompts of the file operations: create, rename, compress, apply a
//! command, describe, select a group, link, the Copy / Move file mask, and
//! the delete / wipe confirmations.

use super::CreateKind;
use crate::app::state::types::{LinkKind, SelectMode};
use crate::app::text_input::TextField;
use std::path::PathBuf;

/// Make folder / new file (F7, `a`).
#[derive(Debug, Clone)]
pub struct MkDirPrompt {
    pub input: TextField,
    pub cursor_idx: usize,
    pub process_multiple: bool,
    /// Folder (`mkdir`), file (`new_file`) or either (`create`).
    pub kind: CreateKind,
}

/// Rename (Shift+F6 on one entry).
#[derive(Debug, Clone)]
pub struct RenamePrompt {
    pub input: TextField,
    pub original: String,
    pub src_path: PathBuf,
    pub parent_dir: PathBuf,
    pub cursor_idx: usize,
}

/// Name of the zip to pack the selection into.
#[derive(Debug, Clone)]
pub struct CompressPrompt {
    pub input: TextField,
    pub targets: Vec<PathBuf>,
    pub dest_dir: PathBuf,
}

/// Folder to extract the selected archives into (Shift+F2).
#[derive(Debug, Clone)]
pub struct ExtractPrompt {
    pub input: TextField,
    pub archives: Vec<PathBuf>,
    /// Relative input is taken from here (the archives' folder).
    pub base_dir: PathBuf,
    /// The other panel shows an archive or a remote folder, so the
    /// proposed folder is the archives' own: the prompt says why.
    pub other_panel_not_local: bool,
}

/// Command to run on each selected file.
#[derive(Debug, Clone)]
pub struct ApplyCommandPrompt {
    pub input: TextField,
    pub targets: Vec<PathBuf>,
}

/// Description of a file (`descript.ion`).
#[derive(Debug, Clone)]
pub struct DescribeFilePrompt {
    pub path: PathBuf,
    pub current_desc: String,
    pub input: TextField,
}

/// Mask to select (`+`) or deselect (`-`) entries.
#[derive(Debug, Clone)]
pub struct SelectGroupPrompt {
    pub mode: SelectMode,
    pub query: TextField,
}

/// Destination of a symbolic or hard link.
#[derive(Debug, Clone)]
pub struct CreateLinkPrompt {
    pub src: PathBuf,
    pub dest_input: TextField,
    pub kind: LinkKind,
}

/// File mask of the Copy / Move dialog, opened over it.
#[derive(Debug, Clone)]
pub struct CopyMoveFilterPrompt {
    pub input: TextField,
}

/// Delete (F8) confirmation with [Delete] / [Cancel] buttons.
#[derive(Debug, Clone)]
pub struct ConfirmDelete {
    pub paths: Vec<PathBuf>,
    pub cursor_idx: usize,
    /// Goes to the recycle bin (else deleted for good).
    pub to_trash: bool,
    /// How many of `paths` are folders (counted once, from the listing, so
    /// drawing the dialog touches no disk and works for remote panels).
    pub folders: usize,
}

/// Wipe (overwrite, then delete) confirmation.
#[derive(Debug, Clone)]
pub struct WipeConfirm {
    pub paths: Vec<PathBuf>,
}

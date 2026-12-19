//! Applied filesystem operations (Command) and their inverses.
//!
//! A [`FsCommand`] records what an operation actually did, with enough
//! detail to reverse it: [`FsCommand::inverse`] returns the command that
//! undoes it, which is itself an ordinary command (so redo is the inverse of
//! an applied undo).

use super::history::Direction;
use crate::config::localization::t;
use crate::fs::LinkKind;
use crate::fs::multi_rename::Step;
use crate::fs::remote::RemoteConn;
use crate::fs::stamp::Stamp;
use crate::fs::transfer::part::Replaced;
use std::path::PathBuf;

/// One file moved or copied from `from` to `to`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStep {
    pub from: PathBuf,
    pub to: PathBuf,
    /// Size and time of the entry the step left: at `to` in a recorded
    /// command, at `from` once [`FsCommand::inverse`] swapped the step.
    pub stamp: Option<Stamp>,
    /// What the copy did to a file that existed at `to`: an overwritten one
    /// keeps the copy from being deleted by an undo; a trashed one is put
    /// back by the undo.
    pub replaced: Replaced,
}

impl FileStep {
    fn swapped(&self) -> Self {
        Self {
            from: self.to.clone(),
            to: self.from.clone(),
            stamp: self.stamp,
            replaced: self.replaced,
        }
    }
}

/// Files of a copy or move, with the folders it created.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileBatch {
    pub files: Vec<FileStep>,
    /// Folders the operation created.
    pub created_dirs: Vec<PathBuf>,
    /// Folders to remove, when empty, after running the batch.
    pub prune_dirs: Vec<PathBuf>,
}

impl FileBatch {
    /// The destinations whose replaced file went to the trash (an undo of
    /// the copy restores them after deleting the copies).
    pub fn trashed_originals(&self) -> Vec<PathBuf> {
        self.files
            .iter()
            .filter(|f| f.replaced == Replaced::Trashed)
            .map(|f| f.to.clone())
            .collect()
    }

    /// A batch of `files` with no folder bookkeeping.
    pub fn of(files: Vec<FileStep>) -> Self {
        Self {
            files,
            ..Self::default()
        }
    }

    /// The batch that runs `files` and then prunes what `self` created.
    fn reversing(&self, files: Vec<FileStep>) -> Self {
        Self {
            files,
            created_dirs: Vec::new(),
            prune_dirs: self.created_dirs.clone(),
        }
    }
}

/// Why an operation is kept in the journal but cannot be undone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Irreversible {
    /// Permanent delete.
    Delete,
    /// Secure wipe.
    Wipe,
    /// Sent to a trash that cannot be read back on this platform.
    Trash,
    /// Copy, move or delete on an SFTP panel.
    Remote,
    /// Copy into or out of an archive, or delete inside one.
    Archive,
}

/// An applied operation.
#[derive(Debug, Clone)]
pub enum FsCommand {
    /// Renames in the order they ran (local, or on a remote connection when `remote` is set).
    Rename {
        steps: Vec<Step>,
        remote: Option<RemoteConn>,
    },
    Move(FileBatch),
    Copy(FileBatch),
    /// Copies deleted by undoing a copy (`from` original → `to` copy).
    RemoveCopies(FileBatch),
    Trash {
        paths: Vec<PathBuf>,
    },
    Restore {
        paths: Vec<PathBuf>,
    },
    /// A folder was created, with the `levels - 1` missing folders above it
    /// (a nested `a/b/c` is one operation).
    MakeDir {
        path: PathBuf,
        levels: usize,
    },
    /// The folder `path` and the `levels - 1` folders above it were removed.
    RemoveDir {
        path: PathBuf,
        levels: usize,
    },
    /// An empty file was created.
    MakeFile {
        path: PathBuf,
    },
    /// An empty file was removed (undoing `MakeFile`).
    RemoveFile {
        path: PathBuf,
    },
    Link {
        link: PathBuf,
        target: PathBuf,
        kind: LinkKind,
    },
    Unlink {
        link: PathBuf,
        target: PathBuf,
        kind: LinkKind,
    },
    NotUndoable {
        kind: Irreversible,
        count: usize,
    },
}

/// The first of the `levels` folders ending at `path` (`a` of `a/b/c`).
pub fn outermost(path: &std::path::Path, levels: usize) -> PathBuf {
    path.ancestors()
        .nth(levels.saturating_sub(1))
        .unwrap_or(path)
        .to_path_buf()
}

impl FsCommand {
    /// The command that reverses this one (`None` when it cannot be undone).
    pub fn inverse(&self) -> Option<Self> {
        Some(match self {
            Self::Rename { steps, remote } => Self::Rename {
                steps: steps
                    .iter()
                    .rev()
                    .map(|s| Step {
                        from: s.to.clone(),
                        to: s.from.clone(),
                    })
                    .collect(),
                remote: remote.clone(),
            },
            Self::Move(batch) => {
                Self::Move(batch.reversing(batch.files.iter().map(FileStep::swapped).collect()))
            }
            Self::Copy(batch) => Self::RemoveCopies(batch.reversing(batch.files.clone())),
            Self::RemoveCopies(batch) => Self::Copy(FileBatch::of(
                batch
                    .files
                    .iter()
                    .map(|f| FileStep {
                        stamp: None,
                        ..f.clone()
                    })
                    .collect(),
            )),
            Self::Trash { paths } => Self::Restore {
                paths: paths.clone(),
            },
            Self::Restore { paths } => Self::Trash {
                paths: paths.clone(),
            },
            Self::MakeDir { path, levels } => Self::RemoveDir {
                path: path.clone(),
                levels: *levels,
            },
            Self::RemoveDir { path, levels } => Self::MakeDir {
                path: path.clone(),
                levels: *levels,
            },
            Self::MakeFile { path } => Self::RemoveFile { path: path.clone() },
            Self::RemoveFile { path } => Self::MakeFile { path: path.clone() },
            Self::Link { link, target, kind } => Self::Unlink {
                link: link.clone(),
                target: target.clone(),
                kind: *kind,
            },
            Self::Unlink { link, target, kind } => Self::Link {
                link: link.clone(),
                target: target.clone(),
                kind: *kind,
            },
            Self::NotUndoable { .. } => return None,
        })
    }

    pub fn is_undoable(&self) -> bool {
        !matches!(self, Self::NotUndoable { .. })
    }

    /// The entries the command touched: `(path, new path)` for renames,
    /// moves and copies, `(path, None)` otherwise.
    pub fn items(&self) -> Vec<(PathBuf, Option<PathBuf>)> {
        let pairs = |files: &[FileStep]| {
            files
                .iter()
                .map(|f| (f.from.clone(), Some(f.to.clone())))
                .collect()
        };
        match self {
            Self::Rename { steps, .. } => steps
                .iter()
                .map(|s| (s.from.clone(), Some(s.to.clone())))
                .collect(),
            Self::Move(b) | Self::Copy(b) => pairs(&b.files),
            Self::RemoveCopies(b) => b.files.iter().map(|f| (f.to.clone(), None)).collect(),
            Self::Trash { paths } | Self::Restore { paths } => {
                paths.iter().map(|p| (p.clone(), None)).collect()
            }
            Self::MakeDir { path, levels } | Self::RemoveDir { path, levels } => {
                vec![(outermost(path, *levels), None)]
            }
            Self::MakeFile { path } | Self::RemoveFile { path } => vec![(path.clone(), None)],
            Self::Link { link, target, .. } | Self::Unlink { link, target, .. } => {
                vec![(link.clone(), Some(target.clone()))]
            }
            Self::NotUndoable { .. } => Vec::new(),
        }
    }

    /// Number of entries (for labels).
    pub fn count(&self) -> usize {
        match self {
            Self::NotUndoable { count, .. } => *count,
            other => other.items().len(),
        }
    }

    /// `true` when the command did nothing (it is not journaled).
    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }

    /// Localized verb ("Move", "Send to trash"...).
    pub fn verb(&self) -> String {
        t(match self {
            Self::Rename { .. } => "journal_verb_rename",
            Self::Move(_) => "journal_verb_move",
            Self::Copy(_) => "journal_verb_copy",
            Self::RemoveCopies(_) => "journal_verb_remove_copies",
            Self::Trash { .. } => "journal_verb_trash",
            Self::Restore { .. } => "journal_verb_restore",
            Self::MakeDir { .. } => "journal_verb_mkdir",
            Self::RemoveDir { .. } => "journal_verb_rmdir",
            Self::MakeFile { .. } => "journal_verb_mkfile",
            Self::RemoveFile { .. } => "journal_verb_rmfile",
            Self::Link { .. } => "journal_verb_link",
            Self::Unlink { .. } => "journal_verb_unlink",
            Self::NotUndoable { kind, .. } => match kind {
                Irreversible::Delete => "journal_verb_delete",
                Irreversible::Wipe => "journal_verb_wipe",
                Irreversible::Trash => "journal_verb_trash",
                Irreversible::Remote => "journal_verb_remote",
                Irreversible::Archive => "journal_verb_archive",
            },
        })
    }

    /// "Move «a.txt»" or "Move (3 items)".
    pub fn label(&self) -> String {
        let items = self.items();
        let subject = match items.as_slice() {
            [(path, _)] => format!("«{}»", shortened(&crate::fs::file_name_lossy(path))),
            _ => t("journal_items").replacen("{}", &self.count().to_string(), 1),
        };
        format!("{} {}", self.verb(), subject)
    }

    /// The operation an undo or redo of this entry names: undo names the
    /// entry ("Undo: Send to trash «a»"). The redo stack keeps what the undo
    /// did (restoring «a»), so redo names its inverse, the operation it does
    /// again ("Redo: Send to trash «a»").
    pub fn label_for(&self, direction: Direction) -> String {
        match direction {
            Direction::Undo => self.label(),
            Direction::Redo => self.inverse().unwrap_or_else(|| self.clone()).label(),
        }
    }
}

/// Longest file name shown in a label (menus stay narrow).
const LABEL_NAME_CHARS: usize = 32;

/// `name`, cut to [`LABEL_NAME_CHARS`] with an ellipsis.
fn shortened(name: &str) -> String {
    crate::text_width::truncate_to_width(name, LABEL_NAME_CHARS)
}

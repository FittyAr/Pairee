/// Represents the git status of a single file in the working tree.
#[derive(Debug, Clone)]
pub struct GitFileStatus {
    /// Path relative to the repository root
    pub path: String,
    /// The kind of change
    pub kind: StatusKind,
    /// Whether this file has staged changes in the index
    pub is_staged: bool,
    /// Whether this file has unstaged modifications or is untracked in the working tree
    pub is_unstaged: bool,
}

/// The type of change a file has in the working tree / index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusKind {
    /// File modified in working tree or index
    Modified,
    /// File newly added (staged or untracked)
    Added,
    /// File deleted
    Deleted,
    /// File not tracked by git
    Untracked,
    /// File renamed
    Renamed,
    /// File has merge conflict
    Conflicted,
}

impl StatusKind {
    /// Returns a short single-character label for display.
    pub fn label(&self) -> &'static str {
        match self {
            StatusKind::Modified => "M",
            StatusKind::Added => "A",
            StatusKind::Deleted => "D",
            StatusKind::Untracked => "?",
            StatusKind::Renamed => "R",
            StatusKind::Conflicted => "!",
        }
    }

    /// The kind whose [`Self::label`] is `label`.
    pub fn from_label(label: &str) -> Option<Self> {
        [
            Self::Modified,
            Self::Added,
            Self::Deleted,
            Self::Untracked,
            Self::Renamed,
            Self::Conflicted,
        ]
        .into_iter()
        .find(|kind| kind.label() == label)
    }
}

/// Reads all changed, staged and untracked files from the repository.
///
/// A failure (corrupt index, unreadable objects, …) is returned, never an
/// empty list: a broken repository must not look clean.
pub fn get_status(repo: &git2::Repository) -> Result<Vec<GitFileStatus>, git2::Error> {
    get_status_scoped(repo, None)
}

/// Like [`get_status`], restricted to `pathspec` (repository-relative,
/// forward slashes; a directory matches everything below it).
pub fn get_status_scoped(
    repo: &git2::Repository,
    pathspec: Option<&str>,
) -> Result<Vec<GitFileStatus>, git2::Error> {
    let mut opts = git2::StatusOptions::new();
    if let Some(spec) = pathspec {
        opts.pathspec(spec)?;
    }
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false)
        .include_unmodified(false)
        .renames_head_to_index(true)
        .renames_index_to_workdir(true);

    let statuses = repo.statuses(Some(&mut opts))?;

    Ok(statuses
        .iter()
        .filter_map(|entry| {
            // A rename's own `path()` is the old name; the file is now at
            // the new one, which is what staging and discarding act on.
            let path = [entry.head_to_index(), entry.index_to_workdir()]
                .into_iter()
                .flatten()
                .find_map(|delta| delta.new_file().path()?.to_str())
                .or_else(|| entry.path().ok())
                .unwrap_or("")
                .to_string();
            if path.is_empty() {
                return None;
            }

            let flags = entry.status();

            let is_staged = flags.intersects(
                git2::Status::INDEX_NEW
                    | git2::Status::INDEX_MODIFIED
                    | git2::Status::INDEX_DELETED
                    | git2::Status::INDEX_RENAMED
                    | git2::Status::INDEX_TYPECHANGE,
            );

            let is_unstaged = flags.intersects(
                git2::Status::WT_NEW
                    | git2::Status::WT_MODIFIED
                    | git2::Status::WT_DELETED
                    | git2::Status::WT_RENAMED
                    | git2::Status::WT_TYPECHANGE,
            );

            let kind = if flags.contains(git2::Status::CONFLICTED) {
                StatusKind::Conflicted
            } else if flags.contains(git2::Status::INDEX_NEW)
                || flags.contains(git2::Status::WT_NEW)
            {
                // Distinguish truly untracked from newly staged
                if flags.contains(git2::Status::WT_NEW) && !flags.contains(git2::Status::INDEX_NEW)
                {
                    StatusKind::Untracked
                } else {
                    StatusKind::Added
                }
            } else if flags.contains(git2::Status::INDEX_DELETED)
                || flags.contains(git2::Status::WT_DELETED)
            {
                StatusKind::Deleted
            } else if flags.contains(git2::Status::INDEX_RENAMED)
                || flags.contains(git2::Status::WT_RENAMED)
            {
                StatusKind::Renamed
            } else {
                StatusKind::Modified
            };

            Some(GitFileStatus {
                path,
                kind,
                is_staged,
                is_unstaged,
            })
        })
        .collect())
}

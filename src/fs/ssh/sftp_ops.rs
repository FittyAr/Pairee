//! Mapping of SFTP `readdir` / `stat` results to [`VfsEntry`]s.

use crate::fs::attrs::FileAttrs;
use crate::fs::vfs::{VfsEntry, is_plain_name};
use ssh2::FileStat;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Final path component as a display name (empty when there is none).
pub(super) fn entry_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Maps one SFTP item to an entry (`None` for `.`, `..`, nameless items and
/// names that are not plain, see [`is_plain_name`]).
/// `readdir` and `lstat` report link attributes, so links are not followed.
pub(super) fn sftp_entry(path: PathBuf, stat: &FileStat) -> Option<VfsEntry> {
    let name = entry_name(&path);
    if !is_plain_name(&name) {
        return None;
    }
    Some(VfsEntry {
        hidden: name.starts_with('.'),
        name,
        path,
        size: stat.size.unwrap_or(0),
        is_dir: stat.is_dir(),
        is_symlink: stat.file_type().is_symlink(),
        modified: stat_time(stat.mtime),
        ..VfsEntry::default()
    })
}

/// Makes the link `entry` (mapped from its `lstat` attributes) describe
/// what it leads to, as local links do: `target` (the `stat` of the link,
/// which follows it) gives the folder flag, size and time, so a link to a
/// folder lists and opens as a folder. The link's own size is kept for
/// walkers that do not follow links. A broken link (`target` is `None`)
/// stays the link it is: not a folder, with its own size, and marked
/// broken (the panel shows it with `!` in the error color).
pub(super) fn follow_link(entry: &mut VfsEntry, target: Option<&FileStat>) {
    entry.link_size = Some(entry.size);
    entry.broken_link = target.is_none();
    if let Some(target) = target {
        entry.is_dir = target.is_dir();
        entry.size = target.size.unwrap_or(0);
        entry.modified = stat_time(target.mtime);
    }
}

/// An SFTP time stamp (seconds since the epoch) as a `SystemTime`.
fn stat_time(secs: Option<u64>) -> Option<SystemTime> {
    secs.map(|secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs))
}

/// Attributes dialog data of a remote entry. SFTP v3 reports numeric
/// owner and group only, and no creation time.
pub(super) fn sftp_attrs(path: &Path, stat: &FileStat) -> FileAttrs {
    let mode = stat.perm.unwrap_or(0);
    let owner = stat.uid.map_or_else(
        || crate::config::localization::t("info_na"),
        |uid| uid.to_string(),
    );
    FileAttrs {
        path: path.to_path_buf(),
        mode,
        has_mode: stat.perm.is_some(),
        readonly: mode & 0o222 == 0,
        size: stat.size.unwrap_or(0),
        modified: stat_time(stat.mtime),
        created: None,
        accessed: stat_time(stat.atime),
        owner,
        group: stat.gid.map(|gid| gid.to_string()),
        nlinks: 1,
    }
}

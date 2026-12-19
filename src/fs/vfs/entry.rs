//! What adapters report for one entry, and the panel listing built from it.

use crate::fs::FileEntry;
use crate::fs::list::ListOptions;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

/// One entry of a [`super::Vfs`] listing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VfsEntry {
    pub name: String,
    pub path: PathBuf,
    /// A folder (for links: what the adapter reports for the link target,
    /// when it follows links in listings).
    pub is_dir: bool,
    pub is_symlink: bool,
    /// A link whose target is missing (adapters that can tell).
    pub broken_link: bool,
    /// Size in bytes (meaningless for folders; walkers ignore it).
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// Creation and last access times, where the adapter knows them.
    pub created: Option<SystemTime>,
    pub accessed: Option<SystemTime>,
    /// Dot-file, or hidden by a platform attribute.
    pub hidden: bool,
    /// For a link: the size of the link itself (walkers that do not follow
    /// links count this instead of the target's `size`).
    pub link_size: Option<u64>,
    /// `(device, inode)` of a file with more than one hard link, so walkers
    /// can count it once; `None` otherwise or where the adapter cannot tell.
    pub hard_link: Option<(u64, u64)>,
    /// Its metadata could not be read: kind and size are unknown.
    pub unreadable: bool,
    /// A named pipe, socket or device (adapters that can tell).
    pub special: Option<crate::fs::special::SpecialKind>,
}

impl VfsEntry {
    /// A folder that is not reached through a link: walkers descend into it.
    pub fn is_real_dir(&self) -> bool {
        self.is_dir && !self.is_symlink
    }

    /// Bytes this entry takes when links are not followed: a link's own
    /// size, the size of anything else.
    pub fn own_size(&self) -> u64 {
        self.link_size.unwrap_or(self.size)
    }

    /// A folder entry at `path` named `name` (archive folders, roots).
    pub fn dir(name: String, path: PathBuf) -> Self {
        Self {
            hidden: name.starts_with('.'),
            name,
            path,
            is_dir: true,
            ..Self::default()
        }
    }

    pub fn into_file_entry(self) -> FileEntry {
        FileEntry {
            name: self.name,
            path: self.path,
            size: self.size,
            is_dir: self.is_dir,
            is_symlink: self.is_symlink,
            broken_link: self.broken_link,
            modified: self.modified,
            created: self.created,
            accessed: self.accessed,
            special: self.special,
            ..Default::default()
        }
    }
}

/// `name` is one plain path component: not empty, `.` or `..`, without
/// separators (`/`, and `\` on Windows) and no root or drive. Names a
/// server sends are checked with it before they are joined to a folder,
/// so a hostile listing can never lead a copy outside its destination.
pub fn is_plain_name(name: &str) -> bool {
    let mut components = Path::new(name).components();
    !name.contains('/')
        && matches!(
            (components.next(), components.next()),
            (Some(Component::Normal(part)), None) if part == name
        )
}

/// The `..` entry shown at the top of the listing of `dir`, if any.
///
/// Folders with a parent get one pointing at it; a root only gets one
/// (pointing at itself) when `show_dotdot_in_root_folders` is set.
pub fn parent_entry(dir: &Path, show_dotdot_in_root_folders: bool) -> Option<FileEntry> {
    let target = match dir.parent() {
        Some(parent) => parent,
        None if show_dotdot_in_root_folders => dir,
        None => return None,
    };
    Some(FileEntry {
        name: "..".to_string(),
        path: target.to_path_buf(),
        size: 0,
        is_dir: true,
        is_symlink: false,
        modified: None,
        ..Default::default()
    })
}

/// `..` plus the visible `children` of `dir`, sorted as `opts` say.
pub fn panel_listing(dir: &Path, children: Vec<VfsEntry>, opts: &ListOptions) -> Vec<FileEntry> {
    let mut entries: Vec<FileEntry> = parent_entry(dir, opts.show_dotdot).into_iter().collect();
    entries.extend(
        children
            .into_iter()
            .filter(|e| opts.show_hidden || !e.hidden)
            .map(VfsEntry::into_file_entry),
    );
    opts.sort(&mut entries);
    entries
}

#[cfg(test)]
mod tests {
    use super::is_plain_name;

    #[test]
    fn plain_names_are_single_components() {
        for ok in ["a.txt", ".hidden", "...", "a b", "ñandú"] {
            assert!(is_plain_name(ok), "{ok:?}");
        }
        for bad in ["", ".", "..", "a/b", "/abs", "a/.", "../x"] {
            assert!(!is_plain_name(bad), "{bad:?}");
        }
        #[cfg(windows)]
        for bad in ["..\\x", "a\\b", "C:x", "C:\\x", "\\\\srv\\share"] {
            assert!(!is_plain_name(bad), "{bad:?}");
        }
    }
}

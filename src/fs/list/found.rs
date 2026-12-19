//! A list of found files shown in a panel (Find file's "Panel" button):
//! each file is read again and named by its path relative to the folder
//! searched, as in the branch view. Files gone since the search are left
//! out.

use super::ListOptions;
use super::branch::branch_entry;
use crate::fs::FileEntry;
use crate::fs::vfs::{Vfs, parent_entry};
use std::path::{Path, PathBuf};

/// The `..` entry, then every path of `paths` that still exists, sorted as
/// `opts` say.
pub fn read_found(
    vfs: &dyn Vfs,
    root: &Path,
    paths: &[PathBuf],
    opts: &ListOptions,
    cancelled: &dyn Fn() -> bool,
) -> Vec<FileEntry> {
    let mut entries: Vec<FileEntry> = parent_entry(root, opts.show_dotdot).into_iter().collect();
    for path in paths {
        if cancelled() {
            break;
        }
        if let Ok(entry) = vfs.stat(path) {
            entries.push(branch_entry(root, entry));
        }
    }
    opts.sort(&mut entries);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::list::SortField;
    use crate::fs::vfs::LocalVfs;

    #[test]
    fn found_files_are_named_below_the_root_and_gone_ones_left_out() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("a")).unwrap();
        std::fs::write(dir.path().join("a").join("x.txt"), b"1").unwrap();
        std::fs::write(dir.path().join("top.txt"), b"2").unwrap();
        let paths = [
            dir.path().join("top.txt"),
            dir.path().join("a").join("x.txt"),
            dir.path().join("gone.txt"),
        ];
        let opts = ListOptions {
            show_hidden: false,
            case_sensitive: false,
            natural: false,
            req_admin: false,
            sort_field: SortField::Name,
            sort_reverse: false,
            folder_by_ext: false,
            show_dotdot: true,
        };
        let names: Vec<String> = read_found(&LocalVfs, dir.path(), &paths, &opts, &|| false)
            .into_iter()
            .map(|e| e.name.replace('\\', "/"))
            .collect();
        assert_eq!(names, ["..", "a/x.txt", "top.txt"]);
    }
}

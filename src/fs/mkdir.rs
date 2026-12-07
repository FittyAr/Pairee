use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

fn run_as_admin_mkdir(path: &Path) -> Result<()> {
    crate::fs::run_in_elevated_helper(vec![crate::fs::FsOperation::MkDir {
        path: path.to_path_buf(),
    }])
}

/// Creates an empty file at `path`; fails if anything exists there.
pub fn create_empty_file(path: &Path) -> std::io::Result<()> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map(|_| ())
}

/// Creates the folder `path` and the missing folders above it (`a/b/c`),
/// returning the folders created, outermost first. Fails when `path`
/// already exists, naming the folder that could not be created and why.
/// With `req_admin`, a folder this process may not create is created by
/// the elevated helper.
pub fn create_directory(path: &Path, req_admin: bool) -> Result<Vec<PathBuf>> {
    let missing = missing_folders(path);
    let mut created = Vec::with_capacity(missing.len());
    for folder in &missing {
        match fs::create_dir(folder) {
            Ok(()) => created.push(folder.clone()),
            Err(e) if req_admin && e.kind() == std::io::ErrorKind::PermissionDenied => {
                run_as_admin_mkdir(path)?;
                return Ok(missing);
            }
            Err(e) => return Err(super::error::localized("fs_error_create_dir", folder, e)),
        }
    }
    Ok(created)
}

/// `path` and the folders above it that do not exist yet, outermost
/// first; just `path` when it exists, so creating it reports that.
fn missing_folders(path: &Path) -> Vec<PathBuf> {
    let mut missing: Vec<PathBuf> = path
        .ancestors()
        .skip(1)
        .take_while(|p| !p.as_os_str().is_empty() && fs::symlink_metadata(p).is_err())
        .map(Path::to_path_buf)
        .collect();
    missing.reverse();
    missing.push(path.to_path_buf());
    missing
}

/// Whether `error` (or its cause) is the system refusing access, the one
/// failure running as administrator can fix.
pub fn is_permission_denied(error: &anyhow::Error) -> bool {
    error
        .chain()
        .filter_map(|cause| cause.downcast_ref::<std::io::Error>())
        .any(|e| e.kind() == std::io::ErrorKind::PermissionDenied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_nested_folders_outermost_first() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a").join("b").join("c");
        let created = create_directory(&path, false).unwrap();
        assert!(path.is_dir());
        let expected = vec![
            dir.path().join("a"),
            dir.path().join("a").join("b"),
            path.clone(),
        ];
        assert_eq!(created, expected);
        let more = dir.path().join("a").join("d");
        assert_eq!(create_directory(&more, false).unwrap(), vec![more]);
    }

    #[test]
    fn an_existing_folder_is_an_error_that_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub1");
        fs::create_dir(&path).unwrap();
        let err = create_directory(&path, false).unwrap_err();
        assert!(!is_permission_denied(&err));
        let io = err.downcast_ref::<std::io::Error>().unwrap();
        assert_eq!(io.kind(), std::io::ErrorKind::AlreadyExists);
        assert!(err.to_string().contains("sub1"), "{err}");
    }

    #[test]
    fn a_file_in_the_way_is_not_a_permission_error() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("f"), b"").unwrap();
        let err = create_directory(&dir.path().join("f").join("x"), false).unwrap_err();
        assert!(!is_permission_denied(&err), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn a_read_only_parent_is_a_permission_error() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let ro = dir.path().join("ro");
        fs::create_dir(&ro).unwrap();
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o555)).unwrap();
        let result = create_directory(&ro.join("x"), false);
        let root = fs::create_dir(ro.join("probe")).is_ok();
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).unwrap();
        if root {
            return; // Running as root: nothing is denied.
        }
        let err = result.unwrap_err();
        assert!(is_permission_denied(&err), "{err}");
    }
}

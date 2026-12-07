use super::privileges::FsOperation;
use crate::fs::transfer::scan::guard::is_within;
use crate::fs::vfs::{LocalVfs, Vfs};
use crate::fs::walk::{WalkOptions, Walker};
use anyhow::{Context, Result};
use std::path::Path;

pub fn run_elevated_helper_loop(temp_file_path: &Path) -> Result<()> {
    let res_file = temp_file_path.with_extension("res");

    let run = || -> Result<()> {
        let content = std::fs::read_to_string(temp_file_path)
            .context("Failed to read operations temp file")?;
        let ops: Vec<FsOperation> =
            serde_json::from_str(&content).context("Failed to deserialize operations JSON")?;

        for op in ops {
            match op {
                FsOperation::Delete { path } => {
                    LocalVfs
                        .remove_all(&path)
                        .with_context(|| format!("Failed to delete: {:?}", path))?;
                }
                FsOperation::MkDir { path } => {
                    std::fs::create_dir_all(&path)
                        .with_context(|| format!("Failed to create directory: {:?}", path))?;
                }
                FsOperation::Copy { src, dst } => {
                    copy_recursive(&src, &dst)
                        .with_context(|| format!("Failed to copy {:?} to {:?}", src, dst))?;
                }
                FsOperation::Move { src, dst } => {
                    move_operation(&src, &dst)
                        .with_context(|| format!("Failed to move {:?} to {:?}", src, dst))?;
                }
                FsOperation::ReadFile {
                    path,
                    output,
                    limit,
                } => {
                    copy_for_viewer(&path, &output, limit)
                        .with_context(|| format!("Failed to read {:?}", path))?;
                }
                FsOperation::List { path, output } => {
                    crate::fs::list::write_listing(&path, &output)
                        .with_context(|| format!("Failed to list {:?}", path))?;
                }
                FsOperation::Chmod { path, mode } => {
                    set_mode(&path, mode)
                        .with_context(|| format!("Failed to set permissions on {:?}", path))?;
                }
            }
        }
        Ok(())
    };

    match run() {
        Ok(_) => {
            let _ = std::fs::write(&res_file, "OK");
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::write(&res_file, format!("{:#}", e));
            Err(e)
        }
    }
}

/// Copies at most `limit` bytes of `path` to `output`, for the viewer.
/// Only a regular file is read (a device or a pipe could never end), and
/// `output` must not exist and must not be a link: the helper runs as
/// root.
#[cfg(unix)]
fn copy_for_viewer(path: &Path, output: &Path, limit: u64) -> std::io::Result<()> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    if !std::fs::metadata(path)?.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .custom_flags(libc::O_NOFOLLOW)
        .open(output)?;
    std::io::copy(&mut std::fs::File::open(path)?.take(limit), &mut out)?;
    Ok(())
}

/// Windows reads through UAC elsewhere; the viewer does not elevate there.
#[cfg(not(unix))]
fn copy_for_viewer(_path: &Path, _output: &Path, _limit: u64) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// Copies `src` (a file, or a folder with everything below it; links are
/// followed, loops are reported) to `dst`.
fn copy_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    if !src.is_dir() {
        return copy_file(src, dst);
    }
    // A folder copied into itself would walk the copy it is making, for ever.
    if is_within(&LocalVfs, dst, src) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            crate::config::localization::t("error_copy_into_itself").replacen(
                "{}",
                &src.to_string_lossy(),
                1,
            ),
        ));
    }
    std::fs::create_dir_all(dst)?;
    for item in Walker::new(&LocalVfs, src, WalkOptions::following(true)) {
        let item = item?;
        let target = dst.join(item.path().strip_prefix(src).unwrap_or(item.path()));
        if item.is_dir() {
            std::fs::create_dir_all(&target)?;
        } else {
            copy_file(item.path(), &target)?;
        }
    }
    Ok(())
}

/// One file, through the atomic write every local copy uses, with its
/// times and attributes.
fn copy_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    // A file retried alone (a copy refused part way) may go into a
    // folder the refused copy could not create.
    if let Some(parent) = dst.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    LocalVfs.write_file(dst, &mut std::fs::File::open(src)?)?;
    let options = crate::fs::transfer::options::TransferOptions::default();
    crate::fs::transfer::metadata::preserve_metadata(src, dst, &options)
}

fn move_operation(src: &Path, dst: &Path) -> std::io::Result<()> {
    if std::fs::rename(src, dst).is_err() {
        copy_recursive(src, dst)?;
        LocalVfs.remove_all(src)?;
    }
    Ok(())
}

fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(path, perms)?;
    }
    #[cfg(not(unix))]
    {
        let _ = (path, mode);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_not_copied_into_itself() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("f.txt"), b"data").unwrap();
        for dst in [src.clone(), src.join("sub").join("copy")] {
            assert!(copy_recursive(&src, &dst).is_err(), "{dst:?}");
        }
        // A failed rename falls back to copying: a move into itself too.
        assert!(!src.join("sub").join("copy").exists());
    }

    #[test]
    fn copies_and_moves_whole_trees() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("sub").join("f.txt"), b"data").unwrap();
        let copy = dir.path().join("copy");
        copy_recursive(&src, &copy).unwrap();
        assert_eq!(
            std::fs::read(copy.join("sub").join("f.txt")).unwrap(),
            b"data"
        );
        let moved = dir.path().join("moved");
        move_operation(&copy, &moved).unwrap();
        assert!(!copy.exists());
        assert_eq!(
            std::fs::read(moved.join("sub").join("f.txt")).unwrap(),
            b"data"
        );
    }

    /// QA-25: a refused file of a copy is retried alone, into the folder
    /// the refused copy could not create.
    #[test]
    fn a_file_is_copied_into_missing_folders() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("f.txt");
        std::fs::write(&src, b"data").unwrap();
        let dst = dir.path().join("a").join("b").join("f.txt");
        copy_recursive(&src, &dst).unwrap();
        assert_eq!(std::fs::read(&dst).unwrap(), b"data");
    }

    /// The viewer's read copies at most the limit, reads only regular
    /// files and never writes over (or through) an existing output.
    #[cfg(unix)]
    #[test]
    fn a_file_is_copied_for_the_viewer_up_to_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("f.txt");
        std::fs::write(&src, b"0123456789").unwrap();
        let out = dir.path().join("out");
        copy_for_viewer(&src, &out, 4).unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"0123");
        assert!(copy_for_viewer(&src, &out, 4).is_err(), "output exists");
        let err = copy_for_viewer(dir.path(), &dir.path().join("o2"), 4).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput, "a folder");
    }
}

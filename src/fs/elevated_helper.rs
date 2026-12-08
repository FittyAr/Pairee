use super::privileges::FsOperation;
use crate::fs::transfer::scan::guard::is_within;
use crate::fs::vfs::{LocalVfs, Vfs};
use crate::fs::walk::{WalkOptions, Walker};
use anyhow::{Context, Result};
use std::path::Path;

pub fn run_elevated_helper_loop(temp_file_path: &Path) -> Result<()> {
    // Says that sudo (or UAC) ran the helper: without it and without a
    // result, the caller knows nothing was done (see `HelperOutcome`).
    let _ = std::fs::write(temp_file_path.with_extension("started"), "");
    let res_file = temp_file_path.with_extension("res");

    let run = || -> Result<()> {
        let content = std::fs::read_to_string(temp_file_path)
            .context("Failed to read operations temp file")?;
        let ops: Vec<FsOperation> =
            serde_json::from_str(&content).context("Failed to deserialize operations JSON")?;
        // The folders `CopyDir` created, given their source's mode and
        // times even when a later operation fails.
        let mut created = Vec::new();
        let result = run_operations(ops, &mut created);
        finish_dirs(&created);
        result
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

/// A folder the helper created, with the source folder it stands for.
type CreatedDir = (std::path::PathBuf, std::path::PathBuf);

/// Runs `ops` in order, recording in `created` the folders `CopyDir`
/// creates; stops at the first failure.
fn run_operations(ops: Vec<FsOperation>, created: &mut Vec<CreatedDir>) -> Result<()> {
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
            FsOperation::CopyDir { src, dst } => {
                make_dir(&src, &dst, created)
                    .with_context(|| format!("Failed to create directory: {:?}", dst))?;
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
    // The folders this copy creates, parents first, with their source.
    let mut created = Vec::new();
    make_dir(src, dst, &mut created)?;
    for item in Walker::new(&LocalVfs, src, WalkOptions::following(true)) {
        let item = item?;
        let target = dst.join(item.path().strip_prefix(src).unwrap_or(item.path()));
        if item.is_dir() {
            make_dir(item.path(), &target, &mut created)?;
        } else {
            copy_file(item.path(), &target)?;
        }
    }
    finish_dirs(&created);
    Ok(())
}

/// Gives the folders in `created` (parents first) the mode and times of
/// their source folder, as their files get, once everything is written in
/// them (a file written in a folder changes its time, and a mode such as
/// `500` would refuse the files): deepest first, best effort. Folders that
/// were already there are not in `created` and keep their own.
fn finish_dirs(created: &[CreatedDir]) {
    let options = crate::fs::transfer::options::TransferOptions::default();
    for (src, dst) in created.iter().rev() {
        let _ = crate::fs::transfer::metadata::preserve_metadata(src, dst, &options);
    }
}

/// Creates the folder `dst` (and its parents) for the source folder `src`,
/// recording it in `created` when it was not there.
fn make_dir(src: &Path, dst: &Path, created: &mut Vec<CreatedDir>) -> std::io::Result<()> {
    if !dst.exists() {
        created.push((src.to_path_buf(), dst.to_path_buf()));
    }
    std::fs::create_dir_all(dst)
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

    /// QC-08: a folder copied as administrator keeps its mode and its
    /// time, as its files do, once its files are written (also inside a
    /// folder that refuses writing); a folder already there keeps its own.
    #[cfg(unix)]
    #[test]
    fn copied_folders_keep_their_mode_and_time() {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        let chmod = |p: &Path, m: u32| {
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
        };
        let modified = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("private");
        std::fs::create_dir_all(src.join("sealed")).unwrap();
        std::fs::write(src.join("sealed").join("b.txt"), b"b").unwrap();
        chmod(&src.join("sealed"), 0o500);
        chmod(&src, 0o700);
        crate::fs::set_modified(&src, old).unwrap();
        let dst = dir.path().join("copy");
        copy_recursive(&src, &dst).unwrap();
        assert_eq!(mode(&dst), 0o700);
        assert_eq!(modified(&dst), old);
        assert_eq!(mode(&dst.join("sealed")), 0o500);
        assert_eq!(
            std::fs::read(dst.join("sealed").join("b.txt")).unwrap(),
            b"b"
        );

        // Copied over a folder that is already there: that one is kept.
        let existing = dir.path().join("existing");
        std::fs::create_dir(&existing).unwrap();
        chmod(&existing, 0o755);
        copy_recursive(&src, &existing).unwrap();
        assert_eq!(mode(&existing), 0o755);

        for sealed in [
            src.join("sealed"),
            dst.join("sealed"),
            existing.join("sealed"),
        ] {
            chmod(&sealed, 0o700);
        }
    }

    /// QD-07: the folders the elevated retry of refused files creates get
    /// the mode and time of their source once their files are written,
    /// deepest first, as a folder copied whole does; a folder already
    /// there keeps its own.
    #[cfg(unix)]
    #[test]
    fn folders_made_for_retried_files_keep_their_mode_and_time() {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        let chmod = |p: &Path, m: u32| {
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
        };
        let modified = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("private");
        std::fs::create_dir_all(src.join("sealed")).unwrap();
        std::fs::write(src.join("secret.txt"), b"a").unwrap();
        std::fs::write(src.join("sealed").join("b.txt"), b"b").unwrap();
        chmod(&src.join("sealed"), 0o500);
        crate::fs::set_modified(&src.join("sealed"), old).unwrap();
        chmod(&src, 0o700);
        crate::fs::set_modified(&src, old).unwrap();
        let existing = dir.path().join("existing");
        std::fs::create_dir(&existing).unwrap();
        chmod(&existing, 0o755);
        let dst = existing.join("private");

        let ops = vec![
            FsOperation::CopyDir {
                src: src.clone(),
                dst: dst.clone(),
            },
            FsOperation::CopyDir {
                src: src.join("sealed"),
                dst: dst.join("sealed"),
            },
            FsOperation::Copy {
                src: src.join("secret.txt"),
                dst: dst.join("secret.txt"),
            },
            FsOperation::Copy {
                src: src.join("sealed").join("b.txt"),
                dst: dst.join("sealed").join("b.txt"),
            },
            // Already there: not one of the folders the retry made.
            FsOperation::CopyDir {
                src: src.clone(),
                dst: existing.clone(),
            },
        ];
        let mut created = Vec::new();
        run_operations(ops, &mut created).unwrap();
        finish_dirs(&created);
        assert_eq!(mode(&dst), 0o700);
        assert_eq!(modified(&dst), old);
        assert_eq!(mode(&dst.join("sealed")), 0o500);
        assert_eq!(modified(&dst.join("sealed")), old);
        assert_eq!(
            std::fs::read(dst.join("sealed").join("b.txt")).unwrap(),
            b"b"
        );
        assert_eq!(mode(&existing), 0o755);

        // A failure part way still gives the folders made so far their
        // mode (the run reports the failure).
        let other = dir.path().join("other");
        let ops = vec![
            FsOperation::CopyDir {
                src: src.clone(),
                dst: other.clone(),
            },
            FsOperation::Copy {
                src: src.join("missing.txt"),
                dst: other.join("missing.txt"),
            },
        ];
        let mut created = Vec::new();
        assert!(run_operations(ops, &mut created).is_err());
        finish_dirs(&created);
        assert_eq!(mode(&other), 0o700);

        for sealed in [src.join("sealed"), dst.join("sealed")] {
            chmod(&sealed, 0o700);
        }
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

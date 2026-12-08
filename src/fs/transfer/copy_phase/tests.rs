//! The stream path (used for SFTP) exercised on local folders: the same
//! adapters' primitives (`create_file`, `replace`, `set_metadata`) without a
//! server.

use super::*;
use crate::fs::transfer::job::TransferJob;
use crate::fs::transfer::part::part_path;
use crate::fs::transfer::scan::{ScanRequest, scan, top_targets};
use crate::fs::vfs::LocalVfs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Local folders reached through the stream copy, as a remote job would.
fn stream_endpoints() -> Endpoints {
    Endpoints {
        local: false,
        ..Endpoints::local()
    }
}

async fn run_stream(
    operation: TransferOperation,
    sources: &[PathBuf],
    destination: &Path,
    options: TransferOptions,
) -> TransferResults {
    run_with(stream_endpoints(), operation, sources, destination, options).await
}

async fn run_with(
    endpoints: Endpoints,
    operation: TransferOperation,
    sources: &[PathBuf],
    destination: &Path,
    options: TransferOptions,
) -> TransferResults {
    let (tx, mut rx) = crate::fs::transfer::events::EventSender::channel();
    tokio::spawn(async move { while rx.recv().await.is_some() {} });
    let job = TransferJob::new(
        operation,
        sources.to_vec(),
        destination.to_path_buf(),
        options,
    );
    let ctl = JobControl::for_job(&job, tx);
    let roots = top_targets(
        sources,
        destination,
        operation,
        Default::default(),
        endpoints.dst.as_ref(),
    );
    let request = ScanRequest {
        roots: &roots,
        operation,
        options: &job.options,
        src_fs: endpoints.src.as_ref(),
        dst_fs: endpoints.dst.as_ref(),
        same_fs: true,
        // As a remote job decides it.
        dst_links: endpoints.src.capabilities().links && endpoints.dst.capabilities().links,
    };
    let scan = scan(&request, &ctl).unwrap();
    let request = CopyRequest {
        operation,
        scan,
        options: &job.options,
        endpoints,
        slot: job.active_conflict.clone(),
    };
    run_copy_phase(request, &ctl, TransferResults::default())
        .await
        .unwrap()
}

/// FS-09: SSH copies honour the conflict setting, verify, keep times and
/// replace atomically.
#[tokio::test]
async fn stream_copies_resolve_conflicts_verify_and_keep_times() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::write(src.join("new.txt"), b"new").unwrap();
    std::fs::write(src.join("sub").join("old.txt"), b"source").unwrap();
    let when = SystemTime::UNIX_EPOCH + Duration::from_secs(1_500_000_000);
    crate::fs::set_modified(&src.join("new.txt"), when).unwrap();
    let dst = dir.path().join("dst");
    std::fs::create_dir_all(dst.join("src").join("sub")).unwrap();
    std::fs::write(dst.join("src").join("sub").join("old.txt"), b"keep").unwrap();

    let options = TransferOptions {
        conflict_resolution: "skip".into(),
        verify_after_copy: true,
        ..TransferOptions::default()
    };
    let results = run_stream(
        TransferOperation::Copy,
        std::slice::from_ref(&src),
        &dst,
        options,
    )
    .await;
    assert_eq!(results.completed_files.len(), 1);
    assert!(results.completed_files[0].verified);
    assert_eq!(results.skipped_files.len(), 1);
    let copied = dst.join("src").join("new.txt");
    assert_eq!(std::fs::read(&copied).unwrap(), b"new");
    assert_eq!(
        std::fs::metadata(&copied).unwrap().modified().unwrap(),
        when
    );
    assert!(!part_path(&copied).exists());
    assert_eq!(
        std::fs::read(dst.join("src").join("sub").join("old.txt")).unwrap(),
        b"keep"
    );
}

/// FS-09 / FS-12: a stream move deletes each source only after its copy,
/// and the emptied folders afterwards.
#[tokio::test]
async fn stream_moves_remove_sources_after_copying() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("tree");
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::write(src.join("sub").join("f.txt"), b"f").unwrap();
    let dst = dir.path().join("out");
    std::fs::create_dir(&dst).unwrap();
    let results = run_stream(
        TransferOperation::Move,
        std::slice::from_ref(&src),
        &dst,
        TransferOptions::default(),
    )
    .await;
    assert_eq!(results.completed_files.len(), 1);
    assert!(!src.exists());
    assert_eq!(
        std::fs::read(dst.join("tree").join("sub").join("f.txt")).unwrap(),
        b"f"
    );
}

/// A source tree with a link to a folder, one to a file and a broken one
/// (relative targets), and a plain file.
#[cfg(unix)]
fn linked_tree(root: &Path) {
    use std::os::unix::fs::symlink;
    std::fs::create_dir_all(root.join("folder")).unwrap();
    std::fs::write(root.join("folder").join("in.txt"), b"in").unwrap();
    std::fs::write(root.join("file.txt"), b"file").unwrap();
    symlink("folder", root.join("to_folder")).unwrap();
    symlink("file.txt", root.join("to_file")).unwrap();
    symlink("missing", root.join("broken")).unwrap();
}

/// QB-01: copies through the adapters (as between the local disk and
/// SFTP) recreate links as links with the same target text, broken ones
/// too, and a move removes the source links; nothing is skipped.
#[cfg(unix)]
#[tokio::test]
async fn stream_copies_and_moves_recreate_links() {
    for operation in [TransferOperation::Copy, TransferOperation::Move] {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("tree");
        linked_tree(&src);
        let dst = dir.path().join("out");
        std::fs::create_dir(&dst).unwrap();
        let results = run_stream(
            operation,
            std::slice::from_ref(&src),
            &dst,
            TransferOptions::default(),
        )
        .await;
        assert!(results.skipped_files.is_empty(), "{results:?}");
        assert!(results.failed_files.is_empty(), "{results:?}");
        assert_eq!(results.completed_files.len(), 5, "{operation:?}");
        let out = dst.join("tree");
        for (name, target) in [
            ("to_folder", "folder"),
            ("to_file", "file.txt"),
            ("broken", "missing"),
        ] {
            let link = out.join(name);
            assert!(link.is_symlink(), "{name} {operation:?}");
            assert_eq!(std::fs::read_link(&link).unwrap(), Path::new(target));
            assert!(!part_path(&link).exists());
        }
        assert_eq!(std::fs::read(out.join("to_file")).unwrap(), b"file");
        assert_eq!(src.exists(), operation == TransferOperation::Copy);
    }
}

/// A local folder seen through an adapter that records how the part file
/// of a copy was opened (resume over SFTP without a server).
#[derive(Debug, Default)]
struct Recorder {
    appended: std::sync::Mutex<Vec<PathBuf>>,
}

impl Vfs for Recorder {
    fn capabilities(&self) -> crate::fs::vfs::Capabilities {
        LocalVfs.capabilities()
    }
    fn list(&self, dir: &Path) -> std::io::Result<Vec<crate::fs::vfs::VfsEntry>> {
        LocalVfs.list(dir)
    }
    fn stat(&self, path: &Path) -> std::io::Result<crate::fs::vfs::VfsEntry> {
        LocalVfs.stat(path)
    }
    fn open_read(&self, path: &Path) -> std::io::Result<Box<dyn std::io::Read + Send>> {
        LocalVfs.open_read(path)
    }
    fn create_file(&self, path: &Path) -> std::io::Result<Box<dyn std::io::Write + Send>> {
        LocalVfs.create_file(path)
    }
    fn append_file(&self, path: &Path) -> std::io::Result<Box<dyn std::io::Write + Send>> {
        self.appended.lock().unwrap().push(path.to_path_buf());
        LocalVfs.append_file(path)
    }
    fn replace(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        LocalVfs.replace(from, to)
    }
    fn mkdir(&self, path: &Path) -> std::io::Result<()> {
        LocalVfs.mkdir(path)
    }
    fn remove_file(&self, path: &Path) -> std::io::Result<()> {
        LocalVfs.remove_file(path)
    }
}

/// Copies `data` into an empty folder whose part file already holds
/// `left`; returns the copy and the part files that were appended to.
async fn resume_with(data: &[u8], left: &[u8]) -> (Vec<u8>, Vec<PathBuf>) {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("big.bin");
    std::fs::write(&src, data).unwrap();
    let dst = dir.path().join("out");
    std::fs::create_dir(&dst).unwrap();
    let copied = dst.join("big.bin");
    std::fs::write(part_path(&copied), left).unwrap();
    let recorder = Arc::new(Recorder::default());
    let endpoints = Endpoints {
        dst: recorder.clone(),
        same_fs: false,
        ..stream_endpoints()
    };
    let options = TransferOptions {
        verify_after_copy: true,
        ..TransferOptions::default()
    };
    let results = run_with(
        endpoints,
        TransferOperation::Copy,
        std::slice::from_ref(&src),
        &dst,
        options,
    )
    .await;
    assert_eq!(results.completed_files.len(), 1);
    assert!(results.completed_files[0].verified);
    assert!(!part_path(&copied).exists());
    let appended = recorder.appended.lock().unwrap().clone();
    (std::fs::read(&copied).unwrap(), appended)
}

/// A remote copy resumes an interrupted part file whose bytes match the
/// source, and starts over when they do not.
#[tokio::test]
async fn stream_copies_resume_matching_part_files() {
    let data: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
    let (copy, appended) = resume_with(&data, &data[..40_000]).await;
    assert_eq!(copy, data);
    assert_eq!(appended.len(), 1);

    let (copy, appended) = resume_with(&data, b"not the source").await;
    assert_eq!(copy, data);
    assert!(appended.is_empty());
}

/// Uploads and downloads through a real SSH server resume the part files
/// an interrupted copy left (opt-in, see `fs::ssh::server_tests`).
#[cfg(pairee_sftp_test)]
#[tokio::test(flavor = "multi_thread")]
async fn sftp_server_copies_resume_part_files_both_ways() {
    use crate::fs::ssh::server_tests::ServerFolder;
    let data: Vec<u8> = (0..3_000_000u32).map(|i| (i % 249) as u8).collect();
    let folder = ServerFolder::new();
    let local = tempfile::tempdir().unwrap();
    let src = local.path().join("big.bin");
    std::fs::write(&src, &data).unwrap();
    let options = || TransferOptions {
        verify_after_copy: true,
        ..TransferOptions::default()
    };

    // Upload over a part file holding the first million bytes.
    let remote = folder.path.join("big.bin");
    folder
        .vfs
        .write_file(&part_path(&remote), &mut &data[..1_000_000])
        .unwrap();
    let up = Endpoints {
        dst: Arc::clone(&folder.vfs),
        same_fs: false,
        ..stream_endpoints()
    };
    let results = run_with(
        up,
        TransferOperation::Copy,
        std::slice::from_ref(&src),
        &folder.path,
        options(),
    )
    .await;
    assert_eq!(
        results.completed_files.len(),
        1,
        "{:?}",
        results.failed_files
    );
    assert!(!folder.vfs.exists(&part_path(&remote)));
    let mut uploaded = Vec::new();
    std::io::Read::read_to_end(&mut folder.vfs.open_read(&remote).unwrap(), &mut uploaded).unwrap();
    assert_eq!(uploaded, data);

    // Download over a local part file.
    let back = local.path().join("back");
    std::fs::create_dir(&back).unwrap();
    std::fs::write(part_path(&back.join("big.bin")), &data[..2_000_000]).unwrap();
    let down = Endpoints {
        src: Arc::clone(&folder.vfs),
        same_fs: false,
        ..stream_endpoints()
    };
    let results = run_with(
        down,
        TransferOperation::Copy,
        std::slice::from_ref(&remote),
        &back,
        options(),
    )
    .await;
    assert_eq!(
        results.completed_files.len(),
        1,
        "{:?}",
        results.failed_files
    );
    assert_eq!(std::fs::read(back.join("big.bin")).unwrap(), data);
}

/// QB-01: links go both ways between the local disk and a real SSH
/// server as links, with the same target text (opt-in, see
/// `fs::ssh::server_tests`); a move from the server removes its links.
#[cfg(all(unix, pairee_sftp_test))]
#[tokio::test(flavor = "multi_thread")]
async fn sftp_server_copies_and_moves_links_both_ways() {
    use crate::fs::ssh::server_tests::ServerFolder;
    let folder = ServerFolder::new();
    assert!(folder.vfs.capabilities().links, "an OpenSSH test server");
    let local = tempfile::tempdir().unwrap();
    let src = local.path().join("tree");
    linked_tree(&src);
    let links = [
        ("to_folder", "folder"),
        ("to_file", "file.txt"),
        ("broken", "missing"),
    ];

    let up = Endpoints {
        dst: Arc::clone(&folder.vfs),
        same_fs: false,
        ..stream_endpoints()
    };
    let results = run_with(
        up,
        TransferOperation::Copy,
        std::slice::from_ref(&src),
        &folder.path,
        TransferOptions::default(),
    )
    .await;
    assert!(results.skipped_files.is_empty(), "{results:?}");
    assert!(results.failed_files.is_empty(), "{results:?}");
    let remote = folder.path.join("tree");
    for (name, target) in links {
        let link = remote.join(name);
        assert!(folder.vfs.stat(&link).unwrap().is_symlink, "{name}");
        assert_eq!(folder.vfs.read_link(&link).unwrap(), Path::new(target));
    }
    let listed = folder.vfs.list(&remote).unwrap();
    let broken = listed.iter().find(|e| e.name == "broken").unwrap();
    assert!(broken.broken_link);
    assert!(listed.iter().any(|e| e.name == "to_folder" && e.is_dir));

    let back = local.path().join("back");
    std::fs::create_dir(&back).unwrap();
    let down = Endpoints {
        src: Arc::clone(&folder.vfs),
        same_fs: false,
        ..stream_endpoints()
    };
    let results = run_with(
        down,
        TransferOperation::Move,
        std::slice::from_ref(&remote),
        &back,
        TransferOptions::default(),
    )
    .await;
    assert!(results.skipped_files.is_empty(), "{results:?}");
    assert!(results.failed_files.is_empty(), "{results:?}");
    for (name, target) in links {
        let link = back.join("tree").join(name);
        assert_eq!(std::fs::read_link(&link).unwrap(), Path::new(target));
    }
    assert!(!folder.vfs.exists(&remote), "moved away");
}

/// A destination whose lookup fails for another reason than "not found"
/// (here a timeout).
#[derive(Debug)]
struct FlakyLookup(PathBuf);

impl Vfs for FlakyLookup {
    fn capabilities(&self) -> crate::fs::vfs::Capabilities {
        LocalVfs.capabilities()
    }
    fn list(&self, dir: &Path) -> std::io::Result<Vec<crate::fs::vfs::VfsEntry>> {
        LocalVfs.list(dir)
    }
    fn stat(&self, path: &Path) -> std::io::Result<crate::fs::vfs::VfsEntry> {
        if path == self.0 {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        LocalVfs.stat(path)
    }
    fn create_file(&self, path: &Path) -> std::io::Result<Box<dyn std::io::Write + Send>> {
        LocalVfs.create_file(path)
    }
    fn replace(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        LocalVfs.replace(from, to)
    }
    fn remove_file(&self, path: &Path) -> std::io::Result<()> {
        LocalVfs.remove_file(path)
    }
}

/// A destination that cannot be looked up is a failure, never a free
/// place to overwrite without asking.
#[tokio::test]
async fn a_destination_that_cannot_be_looked_up_is_not_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("a.txt");
    std::fs::write(&src, b"new").unwrap();
    let dst = dir.path().join("out");
    std::fs::create_dir(&dst).unwrap();
    let existing = dst.join("a.txt");
    std::fs::write(&existing, b"keep").unwrap();
    let endpoints = Endpoints {
        dst: Arc::new(FlakyLookup(existing.clone())),
        same_fs: false,
        ..stream_endpoints()
    };
    let options = TransferOptions {
        conflict_resolution: "skip".into(),
        ..TransferOptions::default()
    };
    let results = run_with(
        endpoints,
        TransferOperation::Copy,
        std::slice::from_ref(&src),
        &dst,
        options,
    )
    .await;
    assert_eq!(results.failed_files.len(), 1);
    assert_eq!(std::fs::read(&existing).unwrap(), b"keep");
}

/// A file copied onto a folder of the same name through an adapter fails
/// and leaves the folder alone (WebDAV would delete it to replace it).
#[tokio::test]
async fn a_stream_copy_never_replaces_a_folder() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("x");
    std::fs::write(&src, b"file").unwrap();
    let dst = dir.path().join("out");
    std::fs::create_dir_all(dst.join("x")).unwrap();
    std::fs::write(dst.join("x").join("keep.txt"), b"keep").unwrap();
    let options = TransferOptions {
        conflict_resolution: "overwrite".into(),
        ..TransferOptions::default()
    };
    let results = run_stream(
        TransferOperation::Copy,
        std::slice::from_ref(&src),
        &dst,
        options,
    )
    .await;
    assert_eq!(results.failed_files.len(), 1);
    assert_eq!(
        std::fs::read(dst.join("x").join("keep.txt")).unwrap(),
        b"keep"
    );
}

/// A destination below a file ("Not a directory") or with a folder where
/// the file goes fails at the destination: the failure names the
/// destination, not the source that was read fine.
#[tokio::test]
async fn destination_errors_name_the_destination() {
    for endpoints in [Endpoints::local(), stream_endpoints()] {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.txt");
        std::fs::write(&src, b"a").unwrap();
        let file = dir.path().join("conf.txt");
        std::fs::write(&file, b"not a folder").unwrap();
        let below_a_file = file.join("sub");
        let results = run_with(
            endpoints.clone(),
            TransferOperation::Copy,
            std::slice::from_ref(&src),
            &below_a_file,
            TransferOptions::default(),
        )
        .await;
        let failed = &results.failed_files[0];
        assert!(failed.at_destination, "{failed:?}");
        assert_eq!(failed.refused_path(), failed.dst);
        assert!(failed.dst.starts_with(&below_a_file), "{failed:?}");

        let out = dir.path().join("out");
        std::fs::create_dir_all(out.join("a.txt")).unwrap();
        let options = TransferOptions {
            conflict_resolution: "overwrite".into(),
            ..TransferOptions::default()
        };
        let results = run_with(
            endpoints,
            TransferOperation::Copy,
            std::slice::from_ref(&src),
            &out,
            options,
        )
        .await;
        let failed = &results.failed_files[0];
        assert_eq!(failed.refused_path(), out.join("a.txt"), "{failed:?}");
    }
}

/// QA-04: copied folders keep the modification time of their source
/// folders, locally and through the adapters; a folder that was already at
/// the destination keeps its own.
#[tokio::test]
async fn copied_folders_keep_their_times() {
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_500_000_000);
    let older = SystemTime::UNIX_EPOCH + Duration::from_secs(1_400_000_000);
    let modified = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
    for endpoints in [Endpoints::local(), stream_endpoints()] {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src").join("folder");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("a.txt"), b"a").unwrap();
        std::fs::write(src.join("sub").join("b.txt"), b"b").unwrap();
        crate::fs::set_modified(&src.join("sub"), older).unwrap();
        crate::fs::set_modified(&src, old).unwrap();
        let dst = dir.path().join("dst");
        std::fs::create_dir(&dst).unwrap();
        let dst_before = modified(&dst);

        let results = run_with(
            endpoints,
            TransferOperation::Copy,
            std::slice::from_ref(&src),
            &dst,
            TransferOptions::default(),
        )
        .await;
        assert_eq!(results.completed_files.len(), 2);
        assert_eq!(modified(&dst.join("folder")), old);
        assert_eq!(modified(&dst.join("folder").join("sub")), older);
        assert!(
            modified(&dst) >= dst_before,
            "the existing folder is not dated"
        );
    }
}

/// QC-08: with *Copy files access mode* copied folders keep their mode,
/// as their files do (a private `700` folder no longer becomes `755`),
/// locally and through the adapters. A folder that refuses writing (`500`)
/// still gets its files, since its mode is set once they are written;
/// without the option the folders get the default mode.
#[cfg(unix)]
#[tokio::test]
async fn copied_folders_keep_their_mode() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
    let chmod = |p: &Path, m: u32| {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
    };
    for endpoints in [Endpoints::local(), stream_endpoints()] {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src").join("private");
        std::fs::create_dir_all(src.join("sealed")).unwrap();
        std::fs::write(src.join("a.txt"), b"a").unwrap();
        std::fs::write(src.join("sealed").join("b.txt"), b"b").unwrap();
        chmod(&src.join("a.txt"), 0o600);
        chmod(&src.join("sealed"), 0o500);
        chmod(&src, 0o700);
        let dst = dir.path().join("dst");
        std::fs::create_dir(&dst).unwrap();
        chmod(&dst, 0o755);

        let results = run_with(
            endpoints.clone(),
            TransferOperation::Copy,
            std::slice::from_ref(&src),
            &dst,
            TransferOptions::default(),
        )
        .await;
        assert_eq!(results.completed_files.len(), 2, "{results:?}");
        let copy = dst.join("private");
        assert_eq!(mode(&copy), 0o700);
        assert_eq!(mode(&copy.join("a.txt")), 0o600);
        assert_eq!(mode(&copy.join("sealed")), 0o500);
        assert_eq!(
            std::fs::read(copy.join("sealed").join("b.txt")).unwrap(),
            b"b"
        );
        assert_eq!(mode(&dst), 0o755, "the existing folder keeps its mode");

        // Without the option the copies get the default mode.
        let plain = dir.path().join("plain");
        std::fs::create_dir(&plain).unwrap();
        let options = TransferOptions {
            preserve_permissions: false,
            ..TransferOptions::default()
        };
        run_with(
            endpoints,
            TransferOperation::Copy,
            std::slice::from_ref(&src),
            &plain,
            options,
        )
        .await;
        assert_ne!(mode(&plain.join("private")), 0o700);

        // The test folder can be removed.
        for copy in [&copy, &plain.join("private")] {
            chmod(&copy.join("sealed"), 0o700);
        }
        chmod(&src.join("sealed"), 0o700);
    }
}

/// A destination as Windows sees a path below a file: every lookup and
/// creation under `self.0` fails with "path not found" (`ERROR_PATH_NOT_FOUND`,
/// os error 3), not "not a directory".
#[derive(Debug)]
struct PathNotFoundBelow(PathBuf);

impl PathNotFoundBelow {
    fn check(&self, path: &Path) -> std::io::Result<()> {
        if path.starts_with(&self.0) {
            return Err(std::io::ErrorKind::NotFound.into());
        }
        Ok(())
    }
}

impl Vfs for PathNotFoundBelow {
    fn capabilities(&self) -> crate::fs::vfs::Capabilities {
        LocalVfs.capabilities()
    }
    fn list(&self, dir: &Path) -> std::io::Result<Vec<crate::fs::vfs::VfsEntry>> {
        self.check(dir)?;
        LocalVfs.list(dir)
    }
    fn stat(&self, path: &Path) -> std::io::Result<crate::fs::vfs::VfsEntry> {
        self.check(path)?;
        LocalVfs.stat(path)
    }
    fn create_file(&self, path: &Path) -> std::io::Result<Box<dyn std::io::Write + Send>> {
        self.check(path)?;
        LocalVfs.create_file(path)
    }
    fn replace(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.check(to)?;
        LocalVfs.replace(from, to)
    }
    fn remove_file(&self, path: &Path) -> std::io::Result<()> {
        LocalVfs.remove_file(path)
    }
}

/// "Path not found" while writing, with the source still there, is the
/// destination's failure on every system (Windows says it for a
/// destination below a file), for local and stream copies alike.
#[tokio::test]
async fn a_missing_destination_path_names_the_destination() {
    for endpoints in [Endpoints::local(), stream_endpoints()] {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.txt");
        std::fs::write(&src, b"a").unwrap();
        let file = dir.path().join("conf.txt");
        std::fs::write(&file, b"not a folder").unwrap();
        let below = file.join("sub");
        let endpoints = Endpoints {
            dst: Arc::new(PathNotFoundBelow(file.clone())),
            same_fs: false,
            ..endpoints
        };
        let results = run_with(
            endpoints,
            TransferOperation::Copy,
            std::slice::from_ref(&src),
            &below,
            TransferOptions::default(),
        )
        .await;
        let failed = &results.failed_files[0];
        assert!(failed.at_destination, "{failed:?}");
        assert_eq!(failed.refused_path(), failed.dst);
    }
}

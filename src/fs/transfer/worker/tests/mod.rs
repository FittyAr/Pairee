#[cfg(unix)]
mod permissions;
mod progress;
mod regressions;

use std::path::Path;
use std::sync::Arc;

use super::super::job::{TransferJob, TransferOperation, TransferResults};
use super::super::options::TransferOptions;
use super::TransferWorker;

/// A job of `operation` on `sources` into `destination`.
fn job(
    operation: TransferOperation,
    sources: &[&Path],
    destination: &Path,
    options: TransferOptions,
) -> TransferJob {
    let sources = sources.iter().map(|p| p.to_path_buf()).collect();
    TransferJob::new(operation, sources, destination.to_path_buf(), options)
}

/// Runs `job` to the end, discarding its events.
async fn run(job: TransferJob) -> anyhow::Result<TransferResults> {
    let (tx, mut rx) = crate::fs::transfer::events::EventSender::channel();
    tokio::spawn(async move { while rx.recv().await.is_some() {} });
    TransferWorker::for_job(job, tx).run().await
}

#[tokio::test]
async fn test_worker_move_directory_tree() {
    let temp_dir = tempfile::tempdir().unwrap();
    let src_root = temp_dir.path().join("src_folder");
    let dst_root = temp_dir.path().join("dst_folder");

    let sub_dir = src_root.join("sub_dir").join("nested");
    std::fs::create_dir_all(&sub_dir).unwrap();

    let file1 = src_root.join("file1.txt");
    let file2 = sub_dir.join("file2.txt");

    std::fs::write(&file1, "content1").unwrap();
    std::fs::write(&file2, "content2").unwrap();

    std::fs::create_dir_all(&dst_root).unwrap();

    let (tx, mut rx) = crate::fs::transfer::events::EventSender::channel();
    let job = TransferJob::new(
        TransferOperation::Move,
        vec![src_root.clone()],
        dst_root.clone(),
        TransferOptions::default(),
    );
    let worker = TransferWorker::for_job(job, tx);

    tokio::spawn(async move { while rx.recv().await.is_some() {} });

    let res = worker.run().await;
    assert!(res.is_ok());

    // Verificar que el destino contenga todos los archivos y carpetas
    let dst_moved_folder = dst_root.join("src_folder");
    assert!(dst_moved_folder.join("file1.txt").exists());
    assert!(
        dst_moved_folder
            .join("sub_dir")
            .join("nested")
            .join("file2.txt")
            .exists()
    );

    // Verificar que el origen (archivos Y estructura de carpetas) fue eliminado por completo
    assert!(!file1.exists());
    assert!(!file2.exists());
    assert!(!sub_dir.exists());
    assert!(!src_root.exists());
}

#[tokio::test]
async fn test_worker_cancel_during_copy() {
    let temp_dir = tempfile::tempdir().unwrap();
    let src = temp_dir.path().join("big");
    let dst = temp_dir.path().join("out");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&dst).unwrap();
    // Several files so cancel has a chance to land mid-job.
    for i in 0..20 {
        std::fs::write(src.join(format!("f{i}.bin")), vec![0u8; 64 * 1024]).unwrap();
    }

    let (tx, mut rx) = crate::fs::transfer::events::EventSender::channel();
    let job = TransferJob::new(
        TransferOperation::Copy,
        vec![src],
        dst.clone(),
        TransferOptions::default(),
    );
    // A timer cannot be trusted to land mid-job (a fast disk copies all of
    // it first): the job starts paused, so it waits at the first file's
    // checkpoint, and is cancelled once the scan is reported.
    job.is_paused
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let cancel_flag = Arc::clone(&job.is_cancelled);
    tokio::spawn(async move {
        let scanned = async {
            while let Some(event) = rx.recv().await {
                if matches!(
                    event,
                    crate::fs::transfer::events::TransferEvent::ScanComplete { .. }
                ) {
                    return;
                }
            }
        };
        let _ = tokio::time::timeout(std::time::Duration::from_secs(10), scanned).await;
        cancel_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        while rx.recv().await.is_some() {}
    });

    let worker = TransferWorker::for_job(job, tx);

    let res = worker.run().await;
    assert!(res.is_err(), "expected cancellation error");
    let msg = res.err().unwrap().to_string().to_lowercase();
    assert!(msg.contains("cancel"), "unexpected error: {msg}");
    let copied = walk_files(&dst);
    assert!(copied.is_empty(), "nothing is copied: {copied:?}");
}

/// Regular files under `dir`, at any depth.
fn walk_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk_files(&path));
        } else {
            found.push(path);
        }
    }
    found
}

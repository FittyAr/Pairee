//! Applies [`TransferEvent`]s to the job they belong to: progress counters,
//! result lists and the human-readable job log. Pure bookkeeping (no UI).
//!
//! The UI applies the events after the fact: the engine may already have
//! stored the job's final results (and status) when the last file events
//! arrive. The result lists are only built from events until then, so a
//! file is never listed twice, and the final results of `JobCompleted`
//! replace them.

use super::events::TransferEvent;
use super::job::{
    SkippedFile, TransferJob, TransferJobStatus, TransferOperation, TransferProgress,
    TransferResults,
};

/// Log texts that depend on the operation.
struct OperationLog {
    scanning: &'static str,
    /// Verb shown for each file ("Copying"...).
    verb: &'static str,
    /// Past tense shown when a file is done (`None`: show the destination).
    done: Option<&'static str>,
}

fn operation_log(op: TransferOperation) -> OperationLog {
    let (scanning, verb, done) = match op {
        TransferOperation::Copy => ("Scanning source files...", "Copying", None),
        TransferOperation::Move => ("Scanning source files...", "Moving", None),
        TransferOperation::Delete => (
            "Scanning source files for deletion...",
            "Deleting",
            Some("Deleted"),
        ),
        TransferOperation::Wipe => (
            "Scanning source files for secure wipe...",
            "Wiping",
            Some("Wiped"),
        ),
        TransferOperation::Compress => (
            "Preparing files for compression...",
            "Compressing",
            Some("Packed"),
        ),
        TransferOperation::Extract => (
            "Preparing archive for extraction...",
            "Extracting",
            Some("Extracted"),
        ),
        TransferOperation::ApplyCommand => (
            "Preparing apply-command targets...",
            "Applying",
            Some("Applied"),
        ),
        TransferOperation::Restore => ("Looking up the trash...", "Restoring", Some("Restored")),
    };
    OperationLog {
        scanning,
        verb,
        done,
    }
}

/// Updates `job` for `event` (events of other jobs must not be passed).
pub fn apply_event(job: &mut TransferJob, event: &TransferEvent) {
    let log = operation_log(job.operation);
    if !apply_file_event(job, &log, event) {
        apply_job_event(job, &log, event);
    }
}

/// Job-level events: start, scan, speed, completion and failure.
fn apply_job_event(job: &mut TransferJob, log: &OperationLog, event: &TransferEvent) {
    match event {
        TransferEvent::JobStarted { job_id } => {
            job.progress = Some(TransferProgress::default());
            if let Some(results) = live_results(job) {
                *results = TransferResults::default();
            }
            job.log_lines.push(format!("[{}] Job started", job_id));
        }
        TransferEvent::ScanStarted { .. } => {
            // Events are applied after the fact: a job the engine already
            // finished keeps its final status.
            if !job.is_terminal() {
                job.status = TransferJobStatus::Scanning;
            }
            job.progress = Some(TransferProgress::default());
            job.log_lines.push(log.scanning.to_string());
        }
        TransferEvent::ScanProgress { files_found, .. } => {
            progress(job, |p| p.files_scanned = *files_found);
        }
        TransferEvent::ScanComplete {
            total_files,
            total_bytes,
            ..
        } => {
            progress(job, |p| {
                p.files_total = *total_files;
                p.bytes_total = *total_bytes;
            });
            job.log_lines.push(format!(
                "Scan complete: {} files, {}",
                total_files,
                bytesize::ByteSize(*total_bytes)
            ));
        }
        TransferEvent::SpeedUpdate {
            bytes_per_second,
            eta_seconds,
            ..
        } => progress(job, |p| {
            p.bytes_per_second = *bytes_per_second;
            p.eta_seconds = *eta_seconds;
        }),
        TransferEvent::JobCompleted { job_id, results } => {
            job.results = results.clone();
            job.log_lines.push(completion_line(job_id, results));
        }
        TransferEvent::Warning { message, .. } => {
            job.log_lines.push(format!("⚠ {message}"));
        }
        TransferEvent::JobFailed { job_id, error } => {
            job.log_lines
                .push(format!("[{}] Job failed: {}", job_id, error));
        }
        // File events are handled by `apply_file_event`; command output is
        // streamed to the terminal screen, not the job log.
        _ => {}
    }
}

/// The last log line of a completed job: a success only when nothing was
/// skipped or failed.
fn completion_line(job_id: &uuid::Uuid, results: &TransferResults) -> String {
    let (skipped, failed) = (results.skipped_files.len(), results.failed_files.len());
    if skipped == 0 && failed == 0 {
        return format!("[{job_id}] Job completed successfully");
    }
    format!(
        "[{job_id}] Job completed: {} done, {skipped} skipped, {failed} failed",
        results.completed_files.len()
    )
}

/// Per-file events. Returns `false` for events that are not about one file.
fn apply_file_event(job: &mut TransferJob, log: &OperationLog, event: &TransferEvent) -> bool {
    match event {
        TransferEvent::FileStarted { file, index, .. } => {
            let file = file.to_string_lossy();
            progress(job, |p| p.current_file = file.to_string());
            job.log_lines
                .push(format!("[{}] {}: {}", index + 1, log.verb, file));
        }
        TransferEvent::FileProgress {
            bytes_copied: done,
            bytes_total: total,
            ..
        }
        | TransferEvent::VerifyProgress {
            bytes_verified: done,
            bytes_total: total,
            ..
        } => progress(job, |p| {
            p.bytes_transferred = *done;
            p.bytes_total = p.bytes_total.max(*total);
        }),
        TransferEvent::FileCompleted { result, .. } => {
            progress(job, |p| p.files_completed += 1);
            if let Some(results) = live_results(job) {
                results.completed_files.push(result.clone());
            }
            job.log_lines.push(match log.done {
                Some(done) => format!("✓ OK: {} {}", done, result.src.to_string_lossy()),
                None => {
                    let hash = if result.verified { " ✓hash" } else { "" };
                    format!("✓ OK{}: {}", hash, result.dst.to_string_lossy())
                }
            });
        }
        TransferEvent::FileFailed { error, .. } => {
            progress(job, |p| p.files_failed += 1);
            if let Some(results) = live_results(job) {
                results.failed_files.push(error.clone());
            }
            job.log_lines.push(format!(
                "✗ FAIL: {} - {}",
                error.src.to_string_lossy(),
                error.error
            ));
        }
        TransferEvent::FileSkipped {
            file,
            reason,
            unasked,
            ..
        } => {
            progress(job, |p| p.files_skipped += 1);
            if let Some(results) = live_results(job) {
                results.skipped_files.push(SkippedFile {
                    src: file.clone(),
                    reason: reason.clone(),
                    unasked: *unasked,
                });
            }
            job.log_lines
                .push(format!("⚠ SKIP: {} - {}", file.to_string_lossy(), reason));
        }
        TransferEvent::ConflictDetected { file, .. } => {
            job.log_lines
                .push(format!("Conflict detected: {}", file.to_string_lossy()));
        }
        TransferEvent::VerifyStarted {
            file, algorithm, ..
        } => {
            job.log_lines.push(format!(
                "🔍 Verifying [{}]: {}",
                algorithm,
                file.to_string_lossy()
            ));
        }
        _ => return false,
    }
    true
}

/// The result lists that events still fill: `None` once the job completed,
/// when the engine has stored its final results (which hold every file).
fn live_results(job: &mut TransferJob) -> Option<&mut TransferResults> {
    (job.status != TransferJobStatus::Completed).then_some(&mut job.results)
}

/// Runs `update` on the job progress, if the job has started.
fn progress(job: &mut TransferJob, update: impl FnOnce(&mut TransferProgress)) {
    if let Some(p) = job.progress.as_mut() {
        update(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use uuid::Uuid;

    #[test]
    fn logs_use_the_operation_verb() {
        let mut job = TransferJob::new(
            TransferOperation::Delete,
            vec![],
            PathBuf::new(),
            Default::default(),
        );
        let job_id = Uuid::new_v4();
        apply_event(&mut job, &TransferEvent::JobStarted { job_id });
        apply_event(
            &mut job,
            &TransferEvent::FileStarted {
                job_id,
                file: PathBuf::from("a"),
                index: 0,
            },
        );
        apply_event(
            &mut job,
            &TransferEvent::FileSkipped {
                job_id,
                file: PathBuf::from("b"),
                reason: "r".into(),
                unasked: false,
            },
        );
        assert_eq!(job.log_lines[1], "[1] Deleting: a");
        assert_eq!(job.progress.as_ref().unwrap().current_file, "a");
        assert_eq!(job.progress.as_ref().unwrap().files_skipped, 1);
        assert_eq!(job.results.skipped_files.len(), 1);
    }

    fn done(name: &str) -> crate::fs::transfer::job::FileTransferResult {
        crate::fs::transfer::control::done(
            std::path::Path::new(name),
            PathBuf::from("out").join(name),
            1,
            std::time::Instant::now(),
        )
    }

    /// QB-05: file events applied after the engine stored the final
    /// results (the UI drains them later) do not list a file twice, and a
    /// late `JobStarted` does not wipe them.
    #[test]
    fn late_events_do_not_list_a_file_twice() {
        let mut job = TransferJob::new(
            TransferOperation::Copy,
            vec![],
            PathBuf::new(),
            Default::default(),
        );
        let job_id = job.id;
        apply_event(&mut job, &TransferEvent::JobStarted { job_id });
        let event = |name| TransferEvent::FileCompleted {
            job_id,
            result: done(name),
        };
        apply_event(&mut job, &event("a"));
        // The engine finishes the job before the UI sees the last file.
        let final_results = TransferResults {
            completed_files: vec![done("a"), done("b")],
            ..Default::default()
        };
        job.status = TransferJobStatus::Completed;
        job.results = final_results.clone();
        apply_event(&mut job, &TransferEvent::JobStarted { job_id });
        apply_event(&mut job, &event("b"));
        apply_event(
            &mut job,
            &TransferEvent::JobCompleted {
                job_id,
                results: final_results,
            },
        );
        let listed: Vec<_> = job.results.completed_files.iter().map(|f| &f.src).collect();
        assert_eq!(listed, [&PathBuf::from("a"), &PathBuf::from("b")]);
        assert!(
            job.log_lines
                .last()
                .unwrap()
                .ends_with("Job completed successfully")
        );
    }

    /// QB-01: a job that skipped or failed entries is not logged as a
    /// success.
    #[test]
    fn a_job_with_skips_is_not_logged_as_a_success() {
        let mut job = TransferJob::new(
            TransferOperation::Copy,
            vec![],
            PathBuf::new(),
            Default::default(),
        );
        let job_id = job.id;
        let results = TransferResults {
            completed_files: vec![done("a")],
            skipped_files: vec![SkippedFile {
                src: PathBuf::from("link"),
                reason: "r".into(),
                unasked: true,
            }],
            ..Default::default()
        };
        apply_event(&mut job, &TransferEvent::JobCompleted { job_id, results });
        assert_eq!(
            job.log_lines.last().unwrap(),
            &format!("[{job_id}] Job completed: 1 done, 1 skipped, 0 failed")
        );
    }
}

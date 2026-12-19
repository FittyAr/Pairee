//! The steps one file goes through in the copy phase.

use super::super::conflict_resolver::{ConflictAction, ConflictResolver};
use super::super::conflict_slot::ConflictSlot;
use super::super::control::{JobControl, failed};
use super::super::events::TransferEvent;
use super::super::job::{
    FailedFile, FileTransferResult, SkippedFile, TransferOperation, TransferResults,
};
use super::super::options::TransferOptions;
use super::super::scan::{CopiedDir, FileMapping, guard};
use super::super::speed::SpeedReporter;
use super::retry::TransferOutcome;
use super::{Endpoints, file_copy};
use crate::config::localization::t;
use anyhow::anyhow;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::time::Instant;

/// State of the copy phase of one job.
pub(super) struct CopyJob<'a> {
    operation: TransferOperation,
    /// The job's options, with the changes made while it runs applied
    /// before each file.
    options: TransferOptions,
    ctl: &'a JobControl,
    fs: &'a Endpoints,
    conflicts: ConflictResolver<'a>,
    results: TransferResults,
    /// Destination folders this job created (dated by
    /// [`Self::date_folders`]; folders that were there keep their times).
    new_dirs: HashSet<PathBuf>,
    /// Sources recreated as links through the adapters
    /// ([`super::super::scan::ScanOutcome::links`]).
    pub links: HashSet<PathBuf>,
    copied: Arc<AtomicU64>,
    _speed: SpeedReporter,
}

impl<'a> CopyJob<'a> {
    pub fn new(
        operation: TransferOperation,
        options: &'a TransferOptions,
        ctl: &'a JobControl,
        (slot, fs): (&'a ConflictSlot, &'a Endpoints),
        results: TransferResults,
        total_bytes: u64,
    ) -> Self {
        let copied = Arc::new(AtomicU64::new(0));
        Self {
            operation,
            options: options.clone(),
            ctl,
            fs,
            conflicts: ConflictResolver {
                options,
                ctl,
                slot,
                src_fs: fs.src.as_ref(),
                dst_fs: fs.dst.as_ref(),
                auto: None,
                skip_identical: false,
            },
            results,
            new_dirs: HashSet::new(),
            links: HashSet::new(),
            _speed: SpeedReporter::spawn(ctl, Arc::clone(&copied), total_bytes),
            copied,
        }
    }

    /// Creates the destination folders and records what the scan refused
    /// (failures) or left out (skips).
    pub fn prepare(
        &mut self,
        dst_dirs: &[PathBuf],
        refused: Vec<FailedFile>,
        skipped: Vec<SkippedFile>,
    ) -> anyhow::Result<()> {
        for dir in dst_dirs {
            let existed = self.fs.dst.exists(dir);
            if self.fs.local {
                crate::fs::transfer::worker::ensure_dir(dir, &mut self.results.created_dirs);
            } else {
                self.fs.dst.mkdir_all(dir);
            }
            if !existed {
                self.new_dirs.insert(dir.clone());
            }
        }
        for skip in skipped {
            self.ctl.file_skipped(&mut self.results, skip);
        }
        for failure in refused {
            self.fail(failure)?;
        }
        Ok(())
    }

    /// Gives the folders this job created the modification time and (with
    /// *Copy files access mode*) the access mode of their source folder,
    /// as their files get, once everything is written in them: writing a
    /// file in a folder changes its time, and a mode such as `500` would
    /// refuse the files. Deepest first; best effort. Folders that were
    /// already there keep their own.
    pub fn finish_folders(&self, dirs: &[CopiedDir]) {
        let times = self.options.preserve_timestamps;
        let modes = self.options.preserve_permissions;
        if !times && !modes {
            return;
        }
        for dir in dirs.iter().rev() {
            if !self.new_dirs.contains(&dir.dst) {
                continue;
            }
            let modified = dir.modified.filter(|_| times);
            // 0 where the source has no Unix mode (a local Windows folder).
            let mode = modes
                .then(|| self.fs.src.attributes(&dir.src).ok().map(|a| a.mode))
                .flatten()
                .filter(|&m| m != 0);
            if modified.is_some() || mode.is_some() {
                let _ = self.fs.dst.set_metadata(&dir.dst, modified, mode);
            }
        }
    }

    pub fn finish(self) -> TransferResults {
        self.results
    }

    /// Copies (or moves) one file.
    pub async fn file(
        &mut self,
        index: usize,
        (src, dst, size): FileMapping,
    ) -> anyhow::Result<()> {
        self.ctl.wait_if_paused().await?;
        self.ctl.live.apply_to(&mut self.options);
        if self.ctl.take_user_skip(&src, &mut self.results) {
            return Ok(());
        }
        let Some(dst) = self.destination(&src, dst).await? else {
            return Ok(());
        };
        self.ctl.file_started(&src, index);
        let start = Instant::now();
        // Local copies recreate links themselves (`transfer_file`).
        let link = !self.fs.local && self.links.contains(&src);
        let transfer = if link {
            file_copy::transfer_link(self.fs, &src, &dst).await?
        } else {
            self.transfer(&src, &dst).await?
        };
        if !transfer.success {
            let at_destination = self.destination_failed(&src, &transfer);
            return self.fail(FailedFile {
                denied: transfer.denied,
                at_destination,
                ..failure(&src, &dst, transfer.last_error, transfer.retries)
            });
        }
        // An adapter's times and permissions would land on the link's
        // target, not on the link.
        if !link {
            self.copy_metadata(&src, &dst);
        }
        if self.operation == TransferOperation::Move
            && let Err(e) = self.fs.src.remove_file(&src)
        {
            let error = t("error_delete_source_failed")
                .replacen("{}", &src.to_string_lossy(), 1)
                .replacen("{}", &e.to_string(), 1);
            return self.fail(FailedFile {
                denied: e.kind() == std::io::ErrorKind::PermissionDenied,
                ..failure(&src, &dst, error, 0)
            });
        }
        let done = FileTransferResult {
            size,
            src_hash: transfer.src_hash,
            dst_hash: transfer.dst_hash,
            verified: transfer.verified,
            duration: start.elapsed(),
            replaced: transfer.replaced,
            dst_stamp: self
                .fs
                .local
                .then(|| crate::fs::stamp::Stamp::of(&dst))
                .flatten(),
            src,
            dst,
        };
        self.ctl.file_completed(&mut self.results, done);
        Ok(())
    }

    async fn transfer(&self, src: &Path, dst: &Path) -> anyhow::Result<TransferOutcome> {
        file_copy::transfer_file(self.fs, src, dst, &self.options, self.ctl, &self.copied).await
    }

    fn copy_metadata(&self, src: &Path, dst: &Path) {
        file_copy::copy_metadata(self.fs, src, dst, &self.options);
    }

    /// Where `src` is written: `None` when it is not copied (the user or the
    /// conflict setting skipped it, it would replace itself, or whether
    /// something is there cannot be told). Copying a file onto itself is
    /// only possible as a renamed duplicate.
    async fn destination(
        &mut self,
        src: &Path,
        mut dst: PathBuf,
    ) -> anyhow::Result<Option<PathBuf>> {
        match self.fs.dst.stat(&dst) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Some(dst)),
            // A server that timed out (or refused the lookup) may still
            // hold a file there: never overwrite it unasked. The error is
            // about the destination (a file where a folder of its path
            // should be...), so it names the destination.
            Err(e) => {
                self.fail(FailedFile {
                    at_destination: true,
                    ..failure(src, &dst, e.to_string(), 0)
                })?;
                return Ok(None);
            }
            Ok(_) => {}
        }
        // A file moved onto itself is already where it goes: nothing to
        // ask (overwriting it with itself would fail). A new letter case is
        // a rename, not this.
        if self.operation == TransferOperation::Move
            && src.file_name() == dst.file_name()
            && self.is_itself(src, &dst)
        {
            let reason = t("transfer_already_in_place").replacen("{}", &src.to_string_lossy(), 1);
            let skipped = SkippedFile {
                src: src.to_path_buf(),
                reason,
                unasked: false,
            };
            self.ctl.file_skipped(&mut self.results, skipped);
            return Ok(None);
        }
        let action = self
            .conflicts
            .resolve(src, &mut dst, &mut self.results)
            .await?;
        if let ConflictAction::Skip = action {
            return Ok(None);
        }
        if self.is_itself(src, &dst) {
            let error = t("error_copy_onto_itself").replacen("{}", &src.to_string_lossy(), 1);
            self.fail(failure(src, &dst, error, 0))?;
            return Ok(None);
        }
        Ok(Some(dst))
    }

    /// Whether a failed transfer of `src` failed at its destination:
    /// errors only writing can give (a file where a folder of the path
    /// should be, a full or read-only volume...), a missing path while the
    /// source is still there (Windows reports a destination below a file as
    /// "path not found", not "not a directory"), or a refusal while the
    /// local source still opens (it was read fine).
    fn destination_failed(&self, src: &Path, transfer: &TransferOutcome) -> bool {
        use std::io::ErrorKind as K;
        match transfer.kind {
            Some(
                K::NotADirectory
                | K::IsADirectory
                | K::AlreadyExists
                | K::DirectoryNotEmpty
                | K::ReadOnlyFilesystem
                | K::StorageFull
                | K::QuotaExceeded
                | K::FileTooLarge
                | K::InvalidFilename,
            ) => true,
            Some(K::NotFound) => self.fs.src.stat(src).is_ok(),
            _ if transfer.denied => self.fs.local && std::fs::File::open(src).is_ok(),
            _ => false,
        }
    }

    /// `dst` is the file `src` itself.
    fn is_itself(&self, src: &Path, dst: &Path) -> bool {
        self.fs.same_fs && guard::same_entry(self.fs.dst.as_ref(), src, dst)
    }

    /// Records a file that could not be transferred; with "halt on error"
    /// the job fails.
    fn fail(&mut self, failed: FailedFile) -> anyhow::Result<()> {
        let error = t("transfer_halted").replacen("{}", &failed.error, 1);
        self.ctl.file_failed(&mut self.results, failed);
        if !self.options.halt_on_error {
            return Ok(());
        }
        self.ctl.emit(TransferEvent::JobFailed {
            job_id: self.ctl.job_id,
            error: error.clone(),
        });
        Err(anyhow!(error))
    }
}

fn failure(src: &Path, dst: &Path, error: String, retries: u32) -> FailedFile {
    FailedFile {
        retries,
        ..failed(src, dst.to_path_buf(), error)
    }
}

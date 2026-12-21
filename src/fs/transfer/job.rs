use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

/// The remote ends of a transfer (Strategy: non-local backend): any pair
/// of connections, or one connection and the local disk.
#[derive(Debug, Clone)]
pub struct RemoteEndpoints {
    pub src: Option<crate::fs::remote::RemoteConn>,
    pub dst: Option<crate::fs::remote::RemoteConn>,
}

/// What a job's `destination` path is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DestinationKind {
    /// Read from the path (see [`super::worker::is_destination_parent_dir`]):
    /// the transfer dialog pre-fills `<folder>/<name>` for a single item,
    /// which is the target path itself.
    #[default]
    Inferred,
    /// The folder the items go into, whatever its name. A folder that
    /// shares its name with the single item copied into it (`/a/project`
    /// into the panel at `/backup/project`) nests instead of merging.
    Folder,
}

#[derive(Debug, Clone)]
pub struct TransferJob {
    pub id: Uuid,
    pub operation: TransferOperation,
    pub sources: Vec<PathBuf>,
    pub destination: PathBuf,
    pub destination_kind: DestinationKind,
    pub options: super::options::TransferOptions,
    pub status: TransferJobStatus,
    pub results: TransferResults,
    pub progress: Option<TransferProgress>,
    pub log_lines: Vec<String>,
    pub is_paused: Arc<std::sync::atomic::AtomicBool>,
    pub is_cancelled: Arc<std::sync::atomic::AtomicBool>,
    pub skip_file_flag: Arc<std::sync::atomic::AtomicBool>,
    pub active_conflict: Arc<crate::fs::transfer::conflict_slot::ConflictSlot>,
    /// Option changes that reach the job while it runs (shared with its
    /// worker; see [`super::live`]).
    pub live: Arc<super::live::LiveOptions>,
    /// When `Some`, the engine runs the remote backend instead of the local worker.
    pub remote: Option<RemoteEndpoints>,
    /// Shell command template for [`TransferOperation::ApplyCommand`] (`%f` = path).
    pub shell_template: Option<String>,
    /// Format, level and password of a [`TransferOperation::Compress`].
    pub compress: crate::fs::archive::create::CompressOptions,
    /// Copy/Move of explicit `(source file, destination file)` pairs instead
    /// of `sources` into `destination` (used to undo/redo operations).
    pub pairs: Option<Vec<(PathBuf, PathBuf)>>,
    /// Folders removed (when empty, deepest first) after the job.
    pub prune_dirs: Vec<PathBuf>,
    /// Paths a delete job puts back from the trash once it removed what
    /// was there (undo of a copy that trashed the files it replaced).
    pub restore_after: Vec<PathBuf>,
}

impl TransferJob {
    pub fn new(
        operation: TransferOperation,
        sources: Vec<PathBuf>,
        destination: PathBuf,
        options: super::options::TransferOptions,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            operation,
            sources,
            destination,
            destination_kind: DestinationKind::Inferred,
            options,
            status: TransferJobStatus::Queued,
            results: TransferResults::default(),
            progress: None,
            log_lines: Vec::new(),
            is_paused: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            is_cancelled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            skip_file_flag: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            active_conflict: Arc::default(),
            live: Arc::default(),
            remote: None,
            shell_template: None,
            compress: Default::default(),
            pairs: None,
            prune_dirs: Vec::new(),
            restore_after: Vec::new(),
        }
    }
    /// Whether the job worked on `source`: the same remote connection, or
    /// the local disk (archives included) for a job without remote endpoints.
    /// local disk (archives included) for a job without SSH endpoints.
    pub fn ran_on(&self, source: &crate::fs::vfs::PanelSource) -> bool {
        let remote = self
            .remote
            .as_ref()
            .and_then(|e| e.src.as_ref().or(e.dst.as_ref()));
        match (source.remote(), remote) {
            (Some(shown), Some(job)) => shown.is_same_server(job),
            (None, None) => true,
            _ => false,
        }
    }

    /// Copy/Move job of explicit file pairs (local only); every destination
    /// folder that is missing is created.
    /// A new job for what failed in this one: a local copy or move retries
    /// each failed file at the destination it was going to (keeping the
    /// folders it was in), a delete or wipe the failed paths; other jobs
    /// (remote, archive) run again as a whole, the conflict setting
    /// deciding about what they already copied. `None` when nothing failed.
    pub fn retry_failed(&self) -> Option<Self> {
        let failed = &self.results.failed_files;
        if failed.is_empty() {
            return None;
        }
        let local_files = matches!(
            self.operation,
            TransferOperation::Copy | TransferOperation::Move
        ) && self.remote.is_none()
            && super::backend::archive_vfs::plan(self).is_none()
            && failed.iter().all(|f| !f.dst.as_os_str().is_empty());
        if local_files {
            let pairs = failed
                .iter()
                .map(|f| (f.src.clone(), f.dst.clone()))
                .collect();
            return Some(Self::for_pairs(self.operation, pairs, self.options.clone()));
        }
        let mut retry = Self::new(
            self.operation,
            self.sources.clone(),
            self.destination.clone(),
            self.options.clone(),
        );
        if matches!(
            self.operation,
            TransferOperation::Delete | TransferOperation::Wipe
        ) {
            retry.sources = failed.iter().map(|f| f.src.clone()).collect();
        }
        retry.destination_kind = self.destination_kind;
        retry.remote = self.remote.clone();
        retry.shell_template = self.shell_template.clone();
        retry.compress = self.compress.clone();
        retry.pairs = self.pairs.clone();
        retry.prune_dirs = self.prune_dirs.clone();
        Some(retry)
    }

    pub fn for_pairs(
        operation: TransferOperation,
        pairs: Vec<(PathBuf, PathBuf)>,
        options: super::options::TransferOptions,
    ) -> Self {
        let sources = pairs.iter().map(|(from, _)| from.clone()).collect();
        let mut job = Self::new(operation, sources, PathBuf::new(), options);
        job.pairs = Some(pairs);
        job
    }

    /// States that `destination` is the folder the items go into (a panel's
    /// folder or an empty destination field), not a target path.
    pub fn into_folder(mut self) -> Self {
        self.destination_kind = DestinationKind::Folder;
        self
    }

    /// Folders to remove after the job when they are empty.
    pub fn with_prune_dirs(mut self, dirs: Vec<PathBuf>) -> Self {
        self.prune_dirs = dirs;
        self
    }

    /// Paths to restore from the trash after the job (see
    /// [`Self::restore_after`]).
    pub fn with_restore_after(mut self, paths: Vec<PathBuf>) -> Self {
        self.restore_after = paths;
        self
    }

    /// Attach remote endpoints (copy/move/delete on remote connections).
    pub fn with_remote(mut self, remote: RemoteEndpoints) -> Self {
        self.remote = Some(remote);
        self
    }

    /// Attaches the remote ends, when there is any (`None`, `None`: local).
    pub fn with_remotes(
        self,
        src: Option<crate::fs::remote::RemoteConn>,
        dst: Option<crate::fs::remote::RemoteConn>,
    ) -> Self {
        if src.is_none() && dst.is_none() {
            return self;
        }
        self.with_remote(RemoteEndpoints { src, dst })
    }

    /// Attach shell template for ApplyCommand (`%f` expands to each source path).
    pub fn with_shell_template(mut self, template: impl Into<String>) -> Self {
        self.shell_template = Some(template.into());
        self
    }

    /// Sets how a compress job writes its archive.
    pub fn with_compress(mut self, options: crate::fs::archive::create::CompressOptions) -> Self {
        self.compress = options;
        self
    }

    /// Requests cancellation and wakes a worker blocked on a conflict prompt.
    pub fn cancel(&self) {
        self.is_cancelled
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.active_conflict.wake();
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.status,
            TransferJobStatus::Scanning
                | TransferJobStatus::Transferring
                | TransferJobStatus::Verifying
                | TransferJobStatus::Paused
        )
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self.status,
            TransferJobStatus::Completed | TransferJobStatus::Failed | TransferJobStatus::Cancelled
        )
    }
}

/// Long-running batch operations shown in the unified Transfer UI.
///
/// Not every variant is a classic “byte copy”: wipe / compress / extract are
/// included so the user learns **one** progress surface (queue, minimize,
/// cancel, log) instead of a separate modal per feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransferOperation {
    Copy,
    Move,
    Delete,
    /// Secure overwrite-then-delete (local paths).
    Wipe,
    /// Pack sources into `destination` archive (e.g. `.zip`).
    Compress,
    /// Unpack archive `sources[0]` into `destination` directory.
    Extract,
    /// Run a shell template once per source path (`shell_template`, `%f`).
    ApplyCommand,
    /// Put trashed `sources` back where they were (local only).
    Restore,
}

impl TransferOperation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::Move => "Move",
            Self::Delete => "Delete",
            Self::Wipe => "Wipe",
            Self::Compress => "Compress",
            Self::Extract => "Extract",
            Self::ApplyCommand => "Apply",
            Self::Restore => "Restore",
        }
    }

    /// Byte-oriented path ops that use the local transfer worker scan/copy phases.
    pub fn uses_local_worker(self) -> bool {
        matches!(self, Self::Copy | Self::Move | Self::Delete)
    }

    /// Ops implemented by the wipe/archive/apply Strategy backends (local only).
    pub fn uses_ops_backend(self) -> bool {
        matches!(
            self,
            Self::Wipe | Self::Compress | Self::ApplyCommand | Self::Restore
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransferJobStatus {
    Queued,
    Scanning,
    Transferring,
    Verifying,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl std::fmt::Display for TransferJobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            TransferJobStatus::Queued => "Queued",
            TransferJobStatus::Scanning => "Scanning",
            TransferJobStatus::Transferring => "Transferring",
            TransferJobStatus::Verifying => "Verifying",
            TransferJobStatus::Paused => "Paused",
            TransferJobStatus::Completed => "Completed",
            TransferJobStatus::Failed => "Failed",
            TransferJobStatus::Cancelled => "Cancelled",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Default)]
pub struct TransferProgress {
    pub current_file: String,
    pub files_scanned: usize,
    pub files_total: usize,
    pub files_completed: usize,
    pub files_failed: usize,
    pub files_skipped: usize,
    pub bytes_total: u64,
    pub bytes_transferred: u64,
    pub bytes_per_second: f64,
    pub eta_seconds: Option<u64>,
}

impl TransferProgress {
    pub fn percent_bytes(&self) -> f32 {
        if self.bytes_total == 0 {
            0.0
        } else {
            (self.bytes_transferred as f32 / self.bytes_total as f32) * 100.0
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TransferResults {
    pub completed_files: Vec<FileTransferResult>,
    pub failed_files: Vec<FailedFile>,
    pub skipped_files: Vec<SkippedFile>,
    /// Destination folders the job created (they did not exist before).
    pub created_dirs: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct FileTransferResult {
    pub src: PathBuf,
    pub dst: PathBuf,
    pub size: u64,
    pub src_hash: Option<String>,
    pub dst_hash: Option<String>,
    /// The copy was read back from the disk and its hash matched the source.
    pub verified: bool,
    pub duration: std::time::Duration,
    /// What happened to a file that existed at the destination.
    pub replaced: super::part::Replaced,
    /// The destination as the job left it (copy/move only).
    pub dst_stamp: Option<crate::fs::stamp::Stamp>,
}

#[derive(Debug, Clone)]
pub struct FailedFile {
    pub src: PathBuf,
    pub dst: PathBuf,
    pub error: String,
    pub retries: u32,
    /// The system refused it for lack of permission: retrying with
    /// administrator rights may work.
    pub denied: bool,
    /// The refusal came from the destination (`dst`), not from `src`.
    pub at_destination: bool,
}

impl FailedFile {
    /// The path the failure is about: the destination when it refused
    /// the file, otherwise the source.
    pub fn refused_path(&self) -> &std::path::Path {
        if self.at_destination {
            &self.dst
        } else {
            &self.src
        }
    }
}

#[derive(Debug, Clone)]
pub struct SkippedFile {
    pub src: PathBuf,
    pub reason: String,
    /// Left out without the user asking (a link that cannot be made at the
    /// destination, an archive entry of a kind that is never extracted),
    /// as opposed to a skip the user chose (Skip, a conflict answer): the
    /// end of the job says so on screen.
    pub unasked: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::transfer::control::failed;
    use std::path::Path;

    fn with_failure(op: TransferOperation, src: &str, dst: &str) -> TransferJob {
        let mut job = TransferJob::new(
            op,
            vec![PathBuf::from("src/proj")],
            PathBuf::from("dst"),
            super::super::options::TransferOptions::default(),
        )
        .into_folder();
        job.results
            .failed_files
            .push(failed(Path::new(src), PathBuf::from(dst), "boom".into()));
        job
    }

    /// A file deep in a copied folder is retried where it was going, not
    /// flat in the destination.
    #[test]
    fn a_retried_local_copy_keeps_the_folders() {
        let job = with_failure(
            TransferOperation::Copy,
            "src/proj/a/f.txt",
            "dst/proj/a/f.txt",
        );
        let retry = job.retry_failed().unwrap();
        assert_ne!(retry.id, job.id);
        assert_eq!(
            retry.pairs,
            Some(vec![("src/proj/a/f.txt".into(), "dst/proj/a/f.txt".into())])
        );
        let mut done = job.clone();
        done.results.failed_files.clear();
        assert!(done.retry_failed().is_none());
    }

    /// Without a destination per file the whole job runs again, the same
    /// way (folder destination, endpoints).
    #[test]
    fn a_retry_without_file_destinations_repeats_the_job() {
        let job = with_failure(TransferOperation::Move, "a.txt", "");
        let retry = job.retry_failed().unwrap();
        assert_eq!(retry.sources, job.sources);
        assert_eq!(retry.destination_kind, DestinationKind::Folder);
        assert!(retry.pairs.is_none());
        let delete = with_failure(TransferOperation::Delete, "src/proj/f", "");
        assert_eq!(
            delete.retry_failed().unwrap().sources,
            [PathBuf::from("src/proj/f")]
        );
    }

    /// A retried compress writes the same format, level and password.
    #[test]
    fn a_retried_compress_keeps_its_options() {
        use crate::fs::archive::create::{
            ArchivePassword, CompressFormat, CompressLevel, CompressOptions,
        };
        let job = with_failure(TransferOperation::Compress, "src/proj", "").with_compress(
            CompressOptions {
                format: CompressFormat::SevenZ,
                level: CompressLevel::Maximum,
                password: ArchivePassword::new("pw"),
            },
        );
        let retry = job.retry_failed().unwrap().compress;
        assert_eq!(retry.format, CompressFormat::SevenZ);
        assert_eq!(retry.level, CompressLevel::Maximum);
        assert!(retry.password.is_some());
    }
}

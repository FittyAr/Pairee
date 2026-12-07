use crate::update::checker::CheckOutcome;
use crate::update::{UpdateInfo, UpdateProgress, UpdateStatus, installer::InstallResult};

/// Self-update check / download / install channels and snapshot.
pub struct UpdateState {
    /// Pending oneshot receiver for the background update check.
    pub check_rx: Option<tokio::sync::oneshot::Receiver<CheckOutcome>>,
    /// Available update info (set after the background check completes).
    pub available: Option<UpdateInfo>,
    /// Current status of an ongoing update installation.
    pub status: UpdateStatus,
    /// Latest phase of a running self-update, from the installer task.
    pub progress_rx: Option<tokio::sync::watch::Receiver<UpdateProgress>>,
    /// Last phase seen, so a reopened update dialog shows it again.
    pub progress: Option<UpdateProgress>,
    /// Pending oneshot receiver for the final installation result.
    pub install_rx: Option<tokio::sync::oneshot::Receiver<Result<InstallResult, String>>>,
}

impl UpdateState {
    /// `true` while a self-update downloads or installs.
    pub fn installing(&self) -> bool {
        self.install_rx.is_some()
    }
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            check_rx: None,
            available: None,
            status: UpdateStatus::Idle,
            progress_rx: None,
            progress: None,
            install_rx: None,
        }
    }
}

/// Auto-update system for Pairee.
///
/// This module handles:
/// - Detecting how Pairee was installed (tarball, deb, rpm, winget, etc.)
/// - Checking GitHub Releases for newer versions (with 1h cache)
/// - Downloading the correct asset for the current platform
/// - Verifying its SHA-256 and minisign signature (both mandatory)
/// - Applying the update (or notifying the user which package-manager command to run)
pub mod assets;
pub mod checker;
pub mod detect;
pub mod downloader;
pub mod http;
pub mod installer;
pub mod signature;
pub mod version;

pub use checker::UpdateInfo;

/// Status of an ongoing update operation.
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateStatus {
    /// No update check has been started.
    Idle,
    /// Checking GitHub API for the latest release.
    Checking,
    /// Downloading the update asset (0.0–1.0 progress).
    Downloading(f32),
    /// The update has been downloaded and is being applied.
    Installing,
    /// The update was applied successfully.
    Done,
    /// An error occurred at some point.
    Error(String),
}

/// Where a running self-update is, as the update dialog shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateProgress {
    /// Downloading the release asset; `total` is 0 while the size is unknown.
    Downloading { received: u64, total: u64 },
    /// Checking the SHA-256 checksum and the minisign signature.
    Verifying,
    /// Replacing the program (or starting the installer).
    Installing,
}

impl UpdateProgress {
    /// How far the update is, 0.0–1.0 (the download is the long part).
    pub fn ratio(&self) -> f64 {
        match *self {
            Self::Downloading { total: 0, .. } => 0.0,
            Self::Downloading { received, total } => {
                (received as f64 / total as f64).clamp(0.0, 1.0)
            }
            Self::Verifying | Self::Installing => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UpdateProgress;

    #[test]
    fn progress_ratio_covers_unknown_sizes_and_later_phases() {
        let at = |received, total| UpdateProgress::Downloading { received, total };
        assert_eq!(at(5, 0).ratio(), 0.0);
        assert_eq!(at(25, 100).ratio(), 0.25);
        assert_eq!(
            at(150, 100).ratio(),
            1.0,
            "a short size hint never overflows"
        );
        assert_eq!(UpdateProgress::Verifying.ratio(), 1.0);
    }
}

//! Applies a downloaded update. The asset is verified (SHA-256 and minisign)
//! in memory here; [`platform`] then installs it from that same buffer.

mod cleanup;
mod extract;
#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(not(target_os = "windows"))]
use unix as platform;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows as platform;

use anyhow::{Context as _, Result};
use tokio::sync::watch;

use super::detect::InstallMethod;
use super::downloader;
use crate::update::checker::ReleaseAsset;
use crate::update::{UpdateInfo, UpdateProgress};

pub use cleanup::remove_stale_files;

/// Result of a completed update.
#[derive(Debug)]
pub enum InstallResult {
    /// The update was applied in-place. The user should restart Pairee.
    RestartRequired,
    /// On Windows, the installer has been invoked. Pairee will close.
    #[cfg(target_os = "windows")]
    WindowsInstallerLaunched,
    /// The managed package-manager command was shown to the user (no action taken here).
    ManagedCommandShown,
}

/// Download and apply an update.
///
/// Each phase is published on `progress` (the download chunk by chunk),
/// waking the event loop so the dialog repaints. The verification and the
/// install are blocking work and run off the async runtime.
pub async fn perform_update(
    info: &UpdateInfo,
    method: &InstallMethod,
    progress: watch::Sender<UpdateProgress>,
) -> Result<InstallResult> {
    if method.is_managed() {
        // Nothing to do on this side — the UI has already shown the command.
        return Ok(InstallResult::ManagedCommandShown);
    }
    tokio::task::spawn_blocking(remove_stale_files);

    let report = |phase| {
        progress.send_replace(phase);
        crate::app::jobs::wake_event_loop();
    };
    #[cfg_attr(not(target_os = "windows"), allow(unused_variables))]
    let (asset, data) = download_verified(info, method, report).await?;

    report(UpdateProgress::Installing);
    #[cfg(target_os = "windows")]
    let install = {
        let (name, installer) = (asset.name.clone(), uses_installer(method));
        move || platform::install(&data, &name, installer)
    };
    #[cfg(not(target_os = "windows"))]
    let install = move || platform::install(&data);
    blocking(install).await
}

/// Downloads the asset that updates an install made through `method` into
/// memory and verifies its SHA-256 and minisign signature, reporting the
/// download and then [`UpdateProgress::Verifying`]. Both side files are
/// mandatory: without them the update is refused (fail closed).
async fn download_verified<'a>(
    info: &'a UpdateInfo,
    method: &InstallMethod,
    report: impl Fn(UpdateProgress),
) -> Result<(&'a ReleaseAsset, Vec<u8>)> {
    let asset = update_asset(info, method)?;
    let sha_asset = find_asset(info, &format!("{}.sha256", asset.name), "checksum")?;
    let sig_asset = find_asset(info, &format!("{}.minisig", asset.name), "signature")?;

    report(UpdateProgress::Downloading {
        received: 0,
        total: asset.size,
    });
    // Install/extract strictly from the verified buffer, so nothing on disk
    // can be swapped between verification and use.
    let mut last_report = None::<std::time::Instant>;
    let data = downloader::download_bytes(
        &asset.browser_download_url,
        asset.size,
        |received, total| {
            // A repaint per chunk is wasted work: about ten a second is smooth.
            if last_report.is_none_or(|t| t.elapsed() >= PROGRESS_INTERVAL) || received == total {
                last_report = Some(std::time::Instant::now());
                report(UpdateProgress::Downloading { received, total });
            }
        },
    )
    .await
    .context("download failed")?;
    let sha_text = download_text(sha_asset).await?;
    let sig_text = download_text(sig_asset).await?;

    report(UpdateProgress::Verifying);
    let name = asset.name.clone();
    let data = blocking(move || {
        let expected = downloader::parse_sha256_file(&sha_text)?;
        downloader::verify_sha256_bytes(&data, &expected).context("SHA-256 verification failed")?;
        super::signature::verify_release_asset(&data, &sig_text, &name)
            .context("signature verification failed")?;
        Ok(data)
    })
    .await?;
    Ok((asset, data))
}

/// Shortest pause between two download progress reports.
const PROGRESS_INTERVAL: std::time::Duration = std::time::Duration::from_millis(100);

/// Runs `work` on the blocking pool; a panic there becomes an error.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .context("the update task stopped unexpectedly")?
}

/// An Inno Setup install updates through the new installer; every other
/// self-updating install replaces the binary from the archive.
fn uses_installer(method: &InstallMethod) -> bool {
    matches!(method, InstallMethod::InnoSetup)
}

/// The release asset that updates an installation made through `method`:
/// the first of [`downloader::update_asset_names`] the release carries.
pub fn update_asset<'a>(info: &'a UpdateInfo, method: &InstallMethod) -> Result<&'a ReleaseAsset> {
    let names = downloader::update_asset_names(&info.version, uses_installer(method));
    names
        .iter()
        .find_map(|name| info.assets.iter().find(|a| &a.name == name))
        .ok_or_else(|| missing(info, &names.join(" / "), "asset"))
}

/// Find a release asset by exact name; refusing to continue without it.
fn find_asset<'a>(info: &'a UpdateInfo, name: &str, what: &str) -> Result<&'a ReleaseAsset> {
    info.assets
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| missing(info, name, what))
}

fn missing(info: &UpdateInfo, name: &str, what: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "Release does not contain {what} '{name}'; refusing to install an unverified update. Available: {}",
        info.assets
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    )
}

/// Download a small UTF-8 side file (checksum / signature).
async fn download_text(asset: &ReleaseAsset) -> Result<String> {
    let bytes = downloader::download_bytes(&asset.browser_download_url, asset.size, |_, _| {})
        .await
        .with_context(|| format!("failed to download {}", asset.name))?;
    String::from_utf8(bytes).with_context(|| format!("{} is not valid UTF-8", asset.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(names: &[&str]) -> UpdateInfo {
        UpdateInfo {
            tag: "v0.11.0".into(),
            version: "0.11.0".into(),
            release_notes: String::new(),
            html_url: String::new(),
            assets: names
                .iter()
                .map(|name| ReleaseAsset {
                    name: (*name).to_string(),
                    browser_download_url: String::new(),
                    size: 0,
                })
                .collect(),
        }
    }

    /// The whole download path against the latest published release: the
    /// asset for this build, its checksum and its signature, with progress
    /// that reaches the full size. Installs nothing. Needs the network:
    /// `cargo test --lib real_release -- --ignored`.
    #[tokio::test]
    #[ignore = "downloads the latest release from GitHub"]
    async fn the_real_release_downloads_and_verifies() {
        let info = crate::update::checker::UpdateChecker::latest_release()
            .await
            .expect("latest release");
        let seen = std::sync::Mutex::new(Vec::new());
        let (asset, data) = download_verified(&info, &InstallMethod::Unknown, |p| {
            seen.lock().unwrap().push(p)
        })
        .await
        .expect("download and verify");
        assert_eq!(data.len() as u64, asset.size);
        let seen = seen.into_inner().unwrap();
        assert_eq!(seen.last(), Some(&UpdateProgress::Verifying));
        assert!(seen.contains(&UpdateProgress::Downloading {
            received: asset.size,
            total: asset.size
        }));
        eprintln!("{} {}: {} reports", info.tag, asset.name, seen.len());
    }

    #[test]
    fn archive_prefers_the_friendly_name_and_accepts_the_legacy_one() {
        let names = downloader::update_asset_names("0.11.0", false);
        let method = InstallMethod::Unknown;
        // A build for a target no release ships (e.g. aarch64 glibc in CI)
        // only knows the legacy name.
        let [friendly, legacy] = names.as_slice() else {
            let [legacy] = names.as_slice() else {
                panic!("expected the friendly and the legacy name: {names:?}");
            };
            assert!(crate::update::assets::platform(env!("PAIREE_TARGET")).is_none());
            assert_eq!(
                &update_asset(&release(&[legacy]), &method).unwrap().name,
                legacy
            );
            return;
        };

        let both = release(&[legacy, friendly]);
        assert_eq!(&update_asset(&both, &method).unwrap().name, friendly);
        let old_only = release(&[legacy]);
        assert_eq!(&update_asset(&old_only, &method).unwrap().name, legacy);
        assert!(update_asset(&release(&["other.zip"]), &method).is_err());
    }
}

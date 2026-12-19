//! Size, free space and file system of a volume, for the drive list.
//! Each volume is asked on a thread of its own with a time limit, so a
//! network mount that stopped answering cannot freeze the list.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long the drive list waits for all the volumes together.
const WAIT: Duration = Duration::from_millis(400);

/// What a volume tells about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeInfo {
    /// Bytes in all.
    pub total: u64,
    /// Bytes the user can still write.
    pub free: u64,
    /// File system (`ext4`, `NTFS`...), when known.
    pub fs_type: Option<String>,
    /// The volume's name (Windows), when it has one.
    pub label: Option<String>,
}

/// [`volume_info`] of every path, in order; `None` for a volume that
/// failed or did not answer in time.
pub fn volume_infos(paths: &[String]) -> Vec<Option<VolumeInfo>> {
    let (tx, rx) = mpsc::channel();
    for (index, path) in paths.iter().enumerate() {
        let (tx, path) = (tx.clone(), PathBuf::from(path));
        // A thread that never returns (a dead network mount) is left
        // behind; its answer is dropped.
        let spawned = std::thread::Builder::new()
            .name("volume-info".into())
            .spawn(move || {
                let _ = tx.send((index, volume_info(&path)));
            });
        if spawned.is_err() {
            break;
        }
    }
    drop(tx);
    let mut infos = vec![None; paths.len()];
    let deadline = Instant::now() + WAIT;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok((index, info)) => infos[index] = info,
            Err(_) => break,
        }
    }
    infos
}

/// Size, free space and file system of the volume holding `path`.
pub fn volume_info(path: &Path) -> Option<VolumeInfo> {
    let (total, free) = space(path)?;
    let (fs_type, label) = names(path);
    Some(VolumeInfo {
        total,
        free,
        fs_type,
        label,
    })
}

#[cfg(unix)]
fn space(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::ffi::OsStrExt;
    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: `statvfs` is plain data; all zeroes is a valid value.
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c_path` is NUL-terminated and `stats` is a valid out value.
    if unsafe { libc::statvfs(c_path.as_ptr(), &mut stats) } != 0 {
        return None;
    }
    // The field widths differ per platform.
    #[allow(clippy::unnecessary_cast)]
    let (blocks, available, size) = (
        stats.f_blocks as u64,
        stats.f_bavail as u64,
        stats.f_frsize as u64,
    );
    Some((blocks.saturating_mul(size), available.saturating_mul(size)))
}

#[cfg(windows)]
fn space(path: &Path) -> Option<(u64, u64)> {
    let wide = wide(path);
    let (mut free, mut total, mut total_free) = (0u64, 0u64, 0u64);
    // SAFETY: `wide` is NUL-terminated and the out values are valid.
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free,
            &mut total,
            &mut total_free,
        )
    };
    (ok != 0).then_some((total, free))
}

#[cfg(not(any(unix, windows)))]
fn space(_path: &Path) -> Option<(u64, u64)> {
    None
}

/// The file system type (from the mounts table) of a Unix volume.
#[cfg(all(unix, not(target_os = "macos")))]
fn names(path: &Path) -> (Option<String>, Option<String>) {
    (crate::fs::transfer::network::mount_fs_type(path), None)
}

/// The file system type macOS reports for the volume.
#[cfg(target_os = "macos")]
fn names(path: &Path) -> (Option<String>, Option<String>) {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c_path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return (None, None);
    };
    // SAFETY: `statfs` is plain data; all zeroes is a valid value.
    let mut stats: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c_path` is NUL-terminated and `stats` is a valid out value.
    if unsafe { libc::statfs(c_path.as_ptr(), &mut stats) } != 0 {
        return (None, None);
    }
    // SAFETY: the kernel NUL-terminates `f_fstypename`.
    let name = unsafe { std::ffi::CStr::from_ptr(stats.f_fstypename.as_ptr()) };
    (Some(name.to_string_lossy().into_owned()), None)
}

/// The file system and the volume name Windows reports for a drive root.
#[cfg(windows)]
fn names(path: &Path) -> (Option<String>, Option<String>) {
    const LEN: usize = 261;
    let root = wide(path);
    let (mut label, mut fs) = ([0u16; LEN], [0u16; LEN]);
    let (mut serial, mut max_len, mut flags) = (0u32, 0u32, 0u32);
    // SAFETY: `root` is NUL-terminated, the buffers hold `LEN` units and
    // the out values are valid.
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW(
            root.as_ptr(),
            label.as_mut_ptr(),
            LEN as u32,
            &mut serial,
            &mut max_len,
            &mut flags,
            fs.as_mut_ptr(),
            LEN as u32,
        )
    };
    if ok == 0 {
        return (None, None);
    }
    let text = |buffer: &[u16]| {
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        Some(String::from_utf16_lossy(&buffer[..end])).filter(|s| !s.is_empty())
    };
    (text(&fs), text(&label))
}

#[cfg(not(any(unix, windows)))]
fn names(_path: &Path) -> (Option<String>, Option<String>) {
    (None, None)
}

#[cfg(windows)]
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_of_a_folder_has_a_size() {
        let dir = tempfile::tempdir().unwrap();
        let info = volume_info(dir.path()).expect("the temporary folder's volume");
        assert!(info.total > 0 && info.free <= info.total);
        let missing = dir.path().join("missing").to_string_lossy().to_string();
        let infos = volume_infos(&[dir.path().to_string_lossy().to_string(), missing]);
        assert_eq!(infos.len(), 2);
        assert!(infos[0].is_some());
        assert!(infos[1].is_none());
    }
}

/// Returns the system drives/mounts for the current OS.
///
/// Windows asks the system which drive letters exist (`GetLogicalDrives`)
/// instead of probing each root: probing a mapped network drive whose
/// server is offline blocks until the network gives up, and this runs on
/// the UI thread. Such a drive is listed; reading it happens in the
/// background like any panel listing.
///
/// Linux and macOS add the volumes mounted at the time (USB disks under
/// `/media` or `/run/media`, disks under `/mnt`, network shares,
/// `/Volumes/*`), so a device plugged in shows on the next read.
pub fn get_system_drives() -> Vec<String> {
    let mut drives = Vec::new();
    #[cfg(windows)]
    {
        // SAFETY: no arguments; returns a bitmask of the drive letters.
        let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
        drives.extend(
            (0..26u8)
                .filter(|bit| mask & (1 << bit) != 0)
                .map(|bit| format!("{}:\\", (b'A' + bit) as char)),
        );
    }
    #[cfg(not(windows))]
    {
        for p in ["/", "/home", "/media", "/mnt", "/tmp"] {
            if std::path::Path::new(p).exists() {
                drives.push(p.to_string());
            }
        }
        #[cfg(target_os = "linux")]
        if let Ok(mounts) = std::fs::read_to_string("/proc/self/mounts") {
            drives.extend(user_mounts(&mounts));
        }
        #[cfg(target_os = "macos")]
        drives.extend(mac_volumes());
        let mut seen = std::collections::HashSet::new();
        drives.retain(|d| seen.insert(d.clone()));
    }
    if drives.is_empty() {
        drives.push("/".to_string());
    }
    drives
}

/// Mount points worth offering in the drive list, from the text of
/// `/proc/self/mounts`: removable and extra disks (below `/media`,
/// `/run/media` or `/mnt`) and network shares wherever they are.
#[cfg(any(target_os = "linux", test))]
fn user_mounts(mounts: &str) -> Vec<String> {
    const NETWORK: [&str; 7] = [
        "nfs",
        "nfs4",
        "cifs",
        "smb3",
        "smbfs",
        "fuse.sshfs",
        "fuse.rclone",
    ];
    let mut found: Vec<String> = mounts
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let point = unescape_mount(fields.nth(1)?);
            let fs_type = fields.next()?;
            let removable = ["/media/", "/run/media/", "/mnt/"]
                .iter()
                .any(|root| point.starts_with(root));
            (removable || NETWORK.contains(&fs_type)).then_some(point)
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// `/proc/self/mounts` writes a space as `\040` (and tab, newline and
/// backslash likewise, in octal).
#[cfg(any(target_os = "linux", test))]
fn unescape_mount(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let octal = bytes
            .get(i + 1..i + 4)
            .filter(|d| bytes[i] == b'\\' && d.iter().all(|c| (b'0'..=b'7').contains(c)));
        if let Some(digits) = octal {
            let value = digits.iter().fold(0u32, |n, d| n * 8 + u32::from(d - b'0'));
            out.push(u8::try_from(value).unwrap_or(b'?'));
            i += 4;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The volumes in `/Volumes`, except the link to the system disk.
#[cfg(target_os = "macos")]
fn mac_volumes() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir("/Volumes") else {
        return Vec::new();
    };
    let mut found: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path().to_string_lossy().into_owned())
        .collect();
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    #[test]
    fn mounted_disks_and_shares_are_offered_and_system_mounts_are_not() {
        let mounts = "\
/dev/nvme0n1p2 / ext4 rw 0 0
proc /proc proc rw 0 0
tmpfs /run/user/1000 tmpfs rw 0 0
/dev/sdb1 /run/media/ana/USB\\040STICK vfat rw 0 0
/dev/sdc1 /media/backup ext4 rw 0 0
/dev/sdd1 /mnt/data ext4 rw 0 0
server:/export /srv/share nfs4 rw 0 0
//nas/music /home/ana/music cifs rw 0 0
portal /run/user/1000/doc fuse.portal rw 0 0
";
        assert_eq!(
            super::user_mounts(mounts),
            [
                "/home/ana/music",
                "/media/backup",
                "/mnt/data",
                "/run/media/ana/USB STICK",
                "/srv/share",
            ]
        );
    }

    #[test]
    fn the_drive_of_the_current_folder_is_listed() {
        let cwd = std::env::current_dir().unwrap();
        let root = cwd
            .ancestors()
            .last()
            .unwrap()
            .to_string_lossy()
            .to_uppercase();
        let drives = super::get_system_drives();
        assert!(
            drives.iter().any(|d| root.starts_with(&d.to_uppercase())
                || d.to_uppercase().starts_with(&root)),
            "{root} in {drives:?}"
        );
    }
}

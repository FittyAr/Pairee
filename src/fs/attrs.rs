use crate::fs::error::LocalizedResult;
use anyhow::Result;
use std::path::Path;
use std::time::SystemTime;

/// File attribute snapshot (cross-platform subset).
#[derive(Debug, Clone)]
pub struct FileAttrs {
    pub path: std::path::PathBuf,
    /// UNIX permission mode bits (rwxrwxrwx), 0 on Windows.
    pub mode: u32,
    /// Whether `mode` means something (not on Windows, nor on a server
    /// that does not report it).
    pub has_mode: bool,
    /// Whether the file is read-only.
    pub readonly: bool,
    /// File size in bytes.
    pub size: u64,
    /// Last modification time.
    pub modified: Option<SystemTime>,
    /// Creation time (available on Windows and some UNIX variants).
    pub created: Option<SystemTime>,
    /// Last access time.
    pub accessed: Option<SystemTime>,
    /// Owner name (UNIX) or "N/A" on Windows.
    pub owner: String,
    /// Group name (UNIX); `None` where there is none.
    pub group: Option<String>,
    /// Number of hard links to this inode.
    pub nlinks: u64,
}

/// Owner name of a file with metadata `meta` (its uid when the name is
/// unknown) on Unix; `None` where the platform does not tell it cheaply.
pub fn owner_of(meta: &std::fs::Metadata) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = meta.uid();
        Some(super::identity::user_name_of(uid).unwrap_or_else(|| uid.to_string()))
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        None
    }
}

/// Group name of a file with metadata `meta` (its gid when the name is
/// unknown) on Unix; `None` elsewhere.
pub fn group_of(meta: &std::fs::Metadata) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let gid = meta.gid();
        Some(super::identity::group_name_of(gid).unwrap_or_else(|| gid.to_string()))
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        None
    }
}

/// Permission bits of `meta` as `rwxr-xr-x` on Unix; `None` elsewhere.
pub fn mode_text_of(meta: &std::fs::Metadata) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some(format_unix_mode(meta.mode()))
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        None
    }
}

/// Reads the file attributes for the given path.
pub fn read_attrs(path: &Path) -> Result<FileAttrs> {
    let meta = std::fs::metadata(path).localized("fs_error_read_metadata", path)?;

    let readonly = meta.permissions().readonly();
    let size = meta.len();
    let modified = meta.modified().ok();
    let created = meta.created().ok();
    let accessed = meta.accessed().ok();

    let owner = owner_of(&meta).unwrap_or_else(|| "N/A".to_string());
    let group = group_of(&meta);
    #[cfg(unix)]
    let (mode, nlinks) = {
        use std::os::unix::fs::MetadataExt;
        (meta.mode(), meta.nlink())
    };

    #[cfg(not(unix))]
    let (mode, nlinks) = (0u32, 1u64);

    Ok(FileAttrs {
        path: path.to_path_buf(),
        mode,
        has_mode: cfg!(unix),
        readonly,
        size,
        modified,
        created,
        accessed,
        owner,
        group,
        nlinks,
    })
}

/// What the Attributes dialog applies: the typed octal mode (if any) and
/// the read-only flag when the user changed it, which wins over the mode's
/// write bits. A flag left alone (`None`) never touches the mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttrChange {
    pub mode: Option<u32>,
    pub readonly: Option<bool>,
}

/// Permission bits of a mode (no file type bits).
const PERMISSION_BITS: u32 = 0o7777;
const WRITE_BITS: u32 = 0o222;
const OWNER_WRITE: u32 = 0o200;

impl AttrChange {
    /// The permission bits to set on an entry whose mode is `current`, on
    /// sources with POSIX modes (local Unix, SFTP): the typed mode (or the
    /// current one), then read-only clears every write bit and writable
    /// restores only the owner's when none is left. Never adds a group or
    /// other write bit the user did not type.
    pub fn resulting_mode(self, current: u32) -> u32 {
        let mode = self.mode.unwrap_or(current) & PERMISSION_BITS;
        match self.readonly {
            Some(true) => mode & !WRITE_BITS,
            Some(false) if mode & WRITE_BITS == 0 => mode | OWNER_WRITE,
            _ => mode,
        }
    }

    /// Applies the change to a local entry: on Unix the one mode from
    /// [`Self::resulting_mode`] (`Permissions::set_readonly(false)` would
    /// make the entry writable by everyone), elsewhere the read-only flag.
    pub fn apply_local(self, path: &Path) -> std::io::Result<()> {
        // The kind of the system's error is kept: a refusal for lack of
        // permission is offered as administrator.
        let failed = |key: &str, e: anyhow::Error| {
            let kind = e
                .chain()
                .find_map(|cause| cause.downcast_ref::<std::io::Error>())
                .map_or(std::io::ErrorKind::Other, std::io::Error::kind);
            let text = crate::config::localization::t(key).replace("{}", &e.to_string());
            std::io::Error::new(kind, text)
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let current = std::fs::metadata(path)
                .localized("fs_error_read_metadata", path)
                .map_err(|e| failed("error_set_unix_mode_failed", e))?
                .permissions()
                .mode();
            let mode = self.resulting_mode(current);
            if mode != current & PERMISSION_BITS {
                set_unix_mode(path, mode).map_err(|e| failed("error_set_unix_mode_failed", e))?;
            }
            Ok(())
        }
        #[cfg(not(unix))]
        match self.readonly {
            Some(readonly) => {
                set_readonly(path, readonly).map_err(|e| failed("error_set_readonly_failed", e))
            }
            None => Ok(()),
        }
    }
}

/// Sets the read-only flag on the file. Not used on Unix, where clearing
/// the flag makes the entry writable by everyone.
#[cfg(any(not(unix), test))]
pub fn set_readonly(path: &Path, readonly: bool) -> Result<()> {
    let meta = std::fs::metadata(path).localized("fs_error_read_metadata", path)?;
    let mut perms = meta.permissions();
    perms.set_readonly(readonly);
    std::fs::set_permissions(path, perms).localized("fs_error_set_permissions", path)
}

/// Sets UNIX permission mode bits on the file (Unix only: elsewhere
/// [`set_readonly`] is the one permission there is).
#[cfg(unix)]
pub fn set_unix_mode(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let perms = std::fs::Permissions::from_mode(mode);
    std::fs::set_permissions(path, perms).localized("fs_error_set_permissions", path)
}

/// Formats a UNIX mode u32 as a human-readable string, e.g. "rwxr-xr--".
pub fn format_unix_mode(mode: u32) -> String {
    let bits = [
        (0o400, 'r'),
        (0o200, 'w'),
        (0o100, 'x'),
        (0o040, 'r'),
        (0o020, 'w'),
        (0o010, 'x'),
        (0o004, 'r'),
        (0o002, 'w'),
        (0o001, 'x'),
    ];
    bits.iter()
        .map(|(mask, ch)| if mode & mask != 0 { *ch } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(mode: Option<u32>, readonly: Option<bool>) -> AttrChange {
        AttrChange { mode, readonly }
    }

    #[test]
    fn readonly_flag_wins_over_the_mode() {
        assert_eq!(change(Some(0o755), Some(true)).resulting_mode(0), 0o555);
        assert_eq!(change(Some(0o444), Some(false)).resulting_mode(0), 0o644);
        assert_eq!(change(Some(0o640), Some(false)).resulting_mode(0), 0o640);
        assert_eq!(change(None, Some(false)).resulting_mode(0o100_644), 0o644);
        assert_eq!(change(None, Some(false)).resulting_mode(0o100_444), 0o644);
        assert_eq!(change(None, Some(true)).resulting_mode(0o100_664), 0o444);
    }

    #[test]
    fn the_typed_mode_is_applied_exactly() {
        for typed in [
            0o600, 0o644, 0o640, 0o400, 0o444, 0o700, 0o755, 0o750, 0o000, 0o4755,
        ] {
            for current in [0o100_644, 0o100_600, 0o100_666, 0o100_444, 0o040_755] {
                assert_eq!(
                    change(Some(typed), None).resulting_mode(current),
                    typed,
                    "typed {typed:o} on {current:o}"
                );
            }
        }
    }

    #[test]
    fn saving_without_changes_keeps_the_mode() {
        for current in [0o644, 0o600, 0o640, 0o400, 0o755, 0o700, 0o444, 0o2775] {
            let kept = change(None, None).resulting_mode(0o100_000 | current);
            assert_eq!(kept, current, "{current:o}");
        }
    }

    #[test]
    fn no_change_widens_group_or_other_write() {
        for typed in [None, Some(0o600), Some(0o644), Some(0o400), Some(0o750)] {
            for readonly in [None, Some(false), Some(true)] {
                for current in [0o100_600, 0o100_644, 0o100_400, 0o100_750] {
                    let mode = change(typed, readonly).resulting_mode(current);
                    let allowed = typed.unwrap_or(current) & 0o7777 | OWNER_WRITE;
                    assert_eq!(mode & !allowed, 0, "{typed:?} {readonly:?} {current:o}");
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn saving_on_disk_applies_exactly_the_chosen_bits() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("key.txt");
        std::fs::write(&path, b"secret").unwrap();
        let mode_of = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

        change(Some(0o600), None).apply_local(&path).unwrap();
        assert_eq!(mode_of(&path), 0o600);
        change(None, None).apply_local(&path).unwrap();
        assert_eq!(mode_of(&path), 0o600);
        change(Some(0o644), None).apply_local(&path).unwrap();
        assert_eq!(mode_of(&path), 0o644);
        change(None, Some(true)).apply_local(&path).unwrap();
        assert_eq!(mode_of(&path), 0o444);
        change(None, Some(false)).apply_local(&path).unwrap();
        assert_eq!(mode_of(&path), 0o644);
    }

    #[test]
    fn test_format_unix_mode() {
        assert_eq!(format_unix_mode(0o755), "rwxr-xr-x");
        assert_eq!(format_unix_mode(0o644), "rw-r--r--");
        assert_eq!(format_unix_mode(0o000), "---------");
    }

    #[test]
    fn test_read_attrs_existing_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("test.txt");
        std::fs::write(&path, b"hello attrs").unwrap();

        let attrs = read_attrs(&path).expect("read_attrs should succeed");
        assert_eq!(attrs.size, 11);
        assert!(!attrs.readonly);
    }

    #[test]
    fn test_set_readonly() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("ro.txt");
        std::fs::write(&path, b"content").unwrap();

        set_readonly(&path, true).expect("set readonly");
        let attrs = read_attrs(&path).unwrap();
        assert!(attrs.readonly);

        // Restore for cleanup
        set_readonly(&path, false).unwrap();
    }
}

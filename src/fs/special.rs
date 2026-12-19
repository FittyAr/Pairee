//! Files that are neither regular files, folders nor links: named pipes,
//! sockets and devices, marked in the panels as `ls -F` marks them.

use std::fs::Metadata;

/// The kind of a special file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialKind {
    /// A named pipe (FIFO).
    Fifo,
    Socket,
    /// A block or character device.
    Device,
}

impl SpecialKind {
    /// The kind of the file `meta` describes (`None` for regular files,
    /// folders and links, and on systems without special files).
    #[cfg(unix)]
    pub fn of(meta: &Metadata) -> Option<Self> {
        use std::os::unix::fs::FileTypeExt;
        let kind = meta.file_type();
        if kind.is_fifo() {
            Some(Self::Fifo)
        } else if kind.is_socket() {
            Some(Self::Socket)
        } else if kind.is_block_device() || kind.is_char_device() {
            Some(Self::Device)
        } else {
            None
        }
    }

    #[cfg(not(unix))]
    pub fn of(_meta: &Metadata) -> Option<Self> {
        None
    }

    /// The mark before its name in the panels.
    pub fn mark(self) -> &'static str {
        match self {
            Self::Fifo => "|",
            Self::Socket => "=",
            Self::Device => "#",
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn devices_and_sockets_are_told_apart_from_files() {
        let null = std::fs::metadata("/dev/null").unwrap();
        assert_eq!(SpecialKind::of(&null), Some(SpecialKind::Device));
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let meta = std::fs::symlink_metadata(&socket).unwrap();
        assert_eq!(SpecialKind::of(&meta), Some(SpecialKind::Socket));
        let file = dir.path().join("f");
        std::fs::write(&file, b"x").unwrap();
        assert_eq!(SpecialKind::of(&std::fs::metadata(&file).unwrap()), None);
    }
}

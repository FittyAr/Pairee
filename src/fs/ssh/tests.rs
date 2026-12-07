//! Unit tests for the server-independent parts of the SSH backend:
//! listing entry mapping, `..` handling, known_hosts path and verdicts.

use super::connection::{host_key_verdict, known_hosts_path_in};
use super::sftp_ops::{follow_link, sftp_attrs, sftp_entry};
use crate::fs::vfs::is_plain_name;
use crate::fs::vfs::parent_entry;
use ssh2::{CheckResult, FileStat};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const S_IFDIR: u32 = 0o040000;
const S_IFREG: u32 = 0o100000;
const S_IFLNK: u32 = 0o120000;

fn stat(mode: u32, size: Option<u64>, mtime: Option<u64>) -> FileStat {
    FileStat {
        size,
        uid: None,
        gid: None,
        perm: Some(mode | 0o644),
        atime: None,
        mtime,
    }
}

/// Socket failures and hang-ups mean a dead session (reconnect); a refused
/// request, a timeout or an SFTP status do not.
#[test]
fn only_socket_failures_count_as_a_lost_connection() {
    use super::vfs::connection_lost;
    let session = |code| ssh2::Error::new(ssh2::ErrorCode::Session(code), "x");
    for lost in [-2, -7, -13, -43, -45] {
        assert!(connection_lost(&session(lost)), "{lost}");
    }
    for kept in [-9, -30, -31, -18] {
        assert!(!connection_lost(&session(kept)), "{kept}");
    }
    assert!(!connection_lost(&ssh2::Error::new(
        ssh2::ErrorCode::SFTP(2),
        "x"
    )));
}

#[test]
fn parent_entry_points_to_parent_for_nested_dirs() {
    let entry = parent_entry(Path::new("/home/user/docs"), false).unwrap();
    assert_eq!(entry.name, "..");
    assert_eq!(entry.path, PathBuf::from("/home/user"));
    assert!(entry.is_dir);
    assert!(!entry.is_symlink);
    assert_eq!(entry.size, 0);
    assert!(entry.modified.is_none());
}

#[test]
fn parent_entry_of_top_level_dir_is_root() {
    let entry = parent_entry(Path::new("/srv"), false).unwrap();
    assert_eq!(entry.path, PathBuf::from("/"));
}

#[test]
fn parent_entry_at_root_depends_on_setting() {
    for root in ["/", ""] {
        assert!(parent_entry(Path::new(root), false).is_none(), "{root:?}");
        let entry = parent_entry(Path::new(root), true).unwrap();
        assert_eq!(entry.name, "..");
        assert_eq!(entry.path, PathBuf::from(root));
    }
}

#[test]
fn real_children_exclude_dot_entries() {
    assert!(is_plain_name("file.txt"));
    assert!(is_plain_name(".hidden"));
    assert!(is_plain_name("..."));
    for skip in ["", ".", "..", "a/b", "/abs", "a/."] {
        assert!(!is_plain_name(skip), "{skip:?}");
    }
    #[cfg(windows)]
    for skip in ["..\\evil", "a\\b", "C:evil", "C:\\evil"] {
        assert!(!is_plain_name(skip), "{skip:?}");
    }
}

#[test]
fn sftp_entry_maps_regular_file_metadata() {
    let path = PathBuf::from("/data/report.csv");
    let entry = sftp_entry(path.clone(), &stat(S_IFREG, Some(42), Some(1_000))).unwrap();
    assert_eq!(entry.name, "report.csv");
    assert_eq!(entry.path, path);
    assert_eq!(entry.size, 42);
    assert!(!entry.is_dir);
    assert!(!entry.is_symlink);
    assert_eq!(
        entry.modified,
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000))
    );
}

#[test]
fn sftp_entry_maps_directories_and_symlinks() {
    let dir = sftp_entry(PathBuf::from("/data/sub"), &stat(S_IFDIR, None, None)).unwrap();
    assert!(dir.is_dir);
    assert!(!dir.is_symlink);
    assert_eq!(dir.size, 0, "missing size defaults to zero");
    assert!(dir.modified.is_none());

    let link = sftp_entry(PathBuf::from("/data/ln"), &stat(S_IFLNK, Some(7), None)).unwrap();
    assert!(link.is_symlink);
    assert!(!link.is_dir);
}

/// A link lists as what it leads to (like a local link): a link to a
/// folder is a folder the panel enters, a link to a file has the file's
/// size and time; the link's own size is kept for walkers.
#[test]
fn links_take_the_kind_size_and_time_of_their_target() {
    let link_stat = stat(S_IFLNK, Some(7), Some(1));
    let mut to_dir = sftp_entry(PathBuf::from("/bin"), &link_stat).unwrap();
    follow_link(&mut to_dir, Some(&stat(S_IFDIR, Some(4096), Some(2_000))));
    assert!(to_dir.is_dir && to_dir.is_symlink);
    assert!(!to_dir.is_real_dir(), "walkers do not descend into links");
    assert_eq!(to_dir.size, 4096);
    assert_eq!(to_dir.link_size, Some(7));
    assert_eq!(to_dir.own_size(), 7);
    assert_eq!(
        to_dir.modified,
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(2_000))
    );
    let file = to_dir.into_file_entry();
    assert!(file.is_dir && file.is_symlink);

    let mut to_file = sftp_entry(PathBuf::from("/data/ln"), &link_stat).unwrap();
    follow_link(&mut to_file, Some(&stat(S_IFREG, Some(42), Some(3))));
    assert!(!to_file.is_dir && to_file.is_symlink);
    assert_eq!(to_file.size, 42);
}

/// A broken link stays a link of its own size, not a folder.
#[test]
fn broken_links_stay_links() {
    let mut broken = sftp_entry(
        PathBuf::from("/data/gone"),
        &stat(S_IFLNK, Some(9), Some(5)),
    )
    .unwrap();
    follow_link(&mut broken, None);
    assert!(broken.is_symlink);
    assert!(!broken.is_dir);
    assert_eq!(broken.size, 9);
    assert_eq!(broken.link_size, Some(9));
    assert_eq!(
        broken.modified,
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(5))
    );
}

#[test]
fn sftp_entry_flags_dot_files_as_hidden() {
    let st = stat(S_IFREG, Some(1), None);
    let hidden = sftp_entry(PathBuf::from("/data/.env"), &st).unwrap();
    assert!(hidden.hidden);
    assert_eq!(hidden.name, ".env");
    assert!(!sftp_entry(PathBuf::from("/data/a"), &st).unwrap().hidden);
}

#[test]
fn sftp_entry_skips_dot_entries() {
    let st = stat(S_IFDIR, None, None);
    // `Path` yields no file name for `..` or the root; both must be dropped.
    assert!(sftp_entry(PathBuf::from("/data/.."), &st).is_none());
    assert!(sftp_entry(PathBuf::from("/"), &st).is_none());
}

#[test]
fn known_hosts_path_is_under_home_ssh_dir() {
    let home = PathBuf::from("home").join("alice");
    let path = known_hosts_path_in(Some(OsString::from(home.as_os_str()))).unwrap();
    assert_eq!(path, home.join(".ssh").join("known_hosts"));
}

#[test]
fn known_hosts_path_requires_a_home_dir() {
    assert!(known_hosts_path_in(None).is_none());
    assert!(known_hosts_path_in(Some(OsString::new())).is_none());
}

#[test]
fn only_matching_host_keys_are_accepted() {
    let kh = Path::new("known_hosts");
    assert!(host_key_verdict(CheckResult::Match, "example.org", 22, Some(kh)).is_ok());

    let mismatch = host_key_verdict(CheckResult::Mismatch, "example.org", 22, Some(kh))
        .unwrap_err()
        .to_string();
    assert!(mismatch.contains("example.org:22"), "{mismatch}");
    assert!(!mismatch.contains("{}"), "{mismatch}");

    let unknown = host_key_verdict(CheckResult::NotFound, "example.org", 2222, Some(kh))
        .unwrap_err()
        .to_string();
    assert!(unknown.contains("example.org:2222"), "{unknown}");
    assert!(unknown.contains("known_hosts"), "{unknown}");
    assert_ne!(unknown, mismatch);

    let failure = host_key_verdict(CheckResult::Failure, "example.org", 22, None)
        .unwrap_err()
        .to_string();
    assert!(failure.contains("example.org:22"), "{failure}");
    assert!(!failure.contains("{}"), "{failure}");
}

#[test]
fn sftp_attrs_show_mode_owner_and_read_only() {
    let mut st = stat(S_IFREG, Some(5), Some(60));
    st.uid = Some(1000);
    st.gid = Some(100);
    let attrs = sftp_attrs(Path::new("/srv/a.txt"), &st);
    assert_eq!(attrs.owner, "1000:100");
    assert_eq!(attrs.mode & 0o777, 0o644);
    assert!(!attrs.readonly);
    assert_eq!(attrs.size, 5);
    assert_eq!(
        attrs.modified,
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(60))
    );
    st.perm = Some(S_IFREG | 0o444);
    assert!(sftp_attrs(Path::new("/srv/a.txt"), &st).readonly);
}

/// Hashed lines made by `ssh-keygen -H` for `192.168.1.240` (port 22) and
/// `[10.0.0.9]:2222`.
const HASHED_KNOWN_HOSTS: &str = "\
|1|7QL90qCovCIr+aDo9b7I+I+kkYs=|f5jy4c/UF2nVq5AoZHJ9H8i9PGk= ssh-ed25519 AAAA
|1|6YvDYD+3GqCLfdG+7JWLFqQYEt4=|sjlGT2O00mpOHeO8bZIrKLSSxmI= ecdsa-sha2-nistp256 AAAA
";

#[test]
fn known_key_types_read_plain_and_hashed_entries_of_the_host() {
    use super::known_hosts::known_key_types;
    let plain = "\
# comment
other.host ssh-rsa AAAA
192.168.1.5,srv ssh-ed25519 AAAA
srv ssh-rsa AAAA
@cert-authority srv ssh-ed25519 AAAA
[srv]:2222 ecdsa-sha2-nistp256 AAAA
";
    assert_eq!(
        known_key_types(plain, "srv", 22),
        ["ssh-ed25519", "ssh-rsa"]
    );
    assert_eq!(known_key_types(plain, "SRV", 2222), ["ecdsa-sha2-nistp256"]);
    assert!(known_key_types(plain, "unknown", 22).is_empty());
    assert_eq!(
        known_key_types(HASHED_KNOWN_HOSTS, "192.168.1.240", 22),
        ["ssh-ed25519"]
    );
    assert_eq!(
        known_key_types(HASHED_KNOWN_HOSTS, "10.0.0.9", 2222),
        ["ecdsa-sha2-nistp256"]
    );
    assert!(known_key_types(HASHED_KNOWN_HOSTS, "10.0.0.9", 22).is_empty());
}

/// A server known by its Ed25519 key is asked for that one first, not the
/// ECDSA key libssh2 would pick (which known_hosts calls a mismatch).
#[test]
fn host_key_prefs_put_known_types_first() {
    use super::known_hosts::host_key_prefs;
    let supported = [
        "ecdsa-sha2-nistp256",
        "ssh-ed25519",
        "rsa-sha2-512",
        "rsa-sha2-256",
        "ssh-rsa",
    ];
    assert_eq!(
        host_key_prefs(&["ssh-ed25519".into()], &supported).as_deref(),
        Some("ssh-ed25519,ecdsa-sha2-nistp256,rsa-sha2-512,rsa-sha2-256,ssh-rsa")
    );
    assert_eq!(
        host_key_prefs(&["ssh-rsa".into(), "ssh-ed25519".into()], &supported).as_deref(),
        Some("rsa-sha2-512,rsa-sha2-256,ssh-rsa,ssh-ed25519,ecdsa-sha2-nistp256")
    );
    assert_eq!(host_key_prefs(&[], &supported), None);
    assert_eq!(
        host_key_prefs(&["sk-ssh-ed25519@openssh.com".into()], &supported),
        None
    );
}

/// A key of a type known_hosts lacks names both types and the file.
#[test]
fn key_type_message_names_the_types_and_the_file() {
    let msg = super::connection::key_type_message(
        "192.168.1.240",
        22,
        "ssh-rsa",
        &["ssh-ed25519".into()],
        Path::new("known_hosts"),
    );
    assert!(msg.contains("192.168.1.240:22"), "{msg}");
    assert!(
        msg.contains("ssh-rsa") && msg.contains("ssh-ed25519"),
        "{msg}"
    );
    assert!(msg.contains("known_hosts"), "{msg}");
    assert!(!msg.contains("{}"), "{msg}");
}

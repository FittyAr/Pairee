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

/// QB-03: SFTP errors keep their kind but show libssh2's message alone,
/// without the internal code (`[SFTP(2)]`).
#[test]
fn sftp_errors_read_without_internal_codes() {
    let error = super::vfs::io_err(ssh2::Error::new(ssh2::ErrorCode::SFTP(2), "no such file"));
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(error.to_string(), "no such file");
    let denied = super::vfs::io_err(ssh2::Error::new(
        ssh2::ErrorCode::SFTP(3),
        "permission denied",
    ));
    assert_eq!(denied.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(!denied.to_string().contains('['), "{denied}");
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
    assert!(!to_dir.broken_link);
    let file = to_dir.into_file_entry();
    assert!(file.is_dir && file.is_symlink);

    let mut to_file = sftp_entry(PathBuf::from("/data/ln"), &link_stat).unwrap();
    follow_link(&mut to_file, Some(&stat(S_IFREG, Some(42), Some(3))));
    assert!(!to_file.is_dir && to_file.is_symlink && !to_file.broken_link);
    assert_eq!(to_file.size, 42);
}

/// QB-02: a broken link stays a link of its own size, not a folder, and is
/// marked broken, as local listings mark it (`!` in the error color).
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
    assert!(broken.clone().into_file_entry().broken_link);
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
    let key = "ssh-ed25519 SHA256:abc";
    assert!(host_key_verdict(CheckResult::Match, "example.org", 22, Some(kh), key).is_ok());

    // A changed key is refused with a warning that names the new key and
    // the file to fix.
    let mismatch = host_key_verdict(CheckResult::Mismatch, "example.org", 22, Some(kh), key)
        .unwrap_err()
        .to_string();
    assert!(mismatch.contains("example.org:22"), "{mismatch}");
    assert!(mismatch.contains("CHANGED"), "{mismatch}");
    assert!(mismatch.contains(key), "{mismatch}");
    assert!(mismatch.contains("known_hosts"), "{mismatch}");
    assert!(!mismatch.contains("{}"), "{mismatch}");

    let unknown = host_key_verdict(CheckResult::NotFound, "example.org", 2222, Some(kh), key)
        .unwrap_err()
        .to_string();
    assert!(unknown.contains("example.org:2222"), "{unknown}");
    assert!(unknown.contains("known_hosts"), "{unknown}");
    assert_ne!(unknown, mismatch);

    let failure = host_key_verdict(CheckResult::Failure, "example.org", 22, None, key)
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
    assert_eq!(attrs.owner, "1000");
    assert_eq!(attrs.group.as_deref(), Some("100"));
    assert!(attrs.has_mode);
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

/// An Ed25519 host key made with `ssh-keygen` for these tests (public).
const TEST_HOST_KEY: &str = "AAAAC3NzaC1lZDI1NTE5AAAAIKTXGJqPSguwGSNtcN9adTZiwcYe1B8Ct3yhVhsJLtxM";

fn test_host_key() -> Vec<u8> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(TEST_HOST_KEY)
        .unwrap()
}

/// What `ssh-keygen -lf` prints for the key.
#[test]
fn host_key_fingerprints_are_in_openssh_form() {
    assert_eq!(
        super::known_hosts::fingerprint(&test_host_key()),
        "SHA256:HKpZ2uqs5STCJLwM6jW4TKd/7QKIv27KAUodHXHh5nU"
    );
}

/// Whether libssh2 (as `verify_host_key` uses it) finds `key` for
/// `host:port` in the known_hosts file at `path`.
fn check(path: &Path, host: &str, port: u16, key: &[u8]) -> CheckResult {
    let session = ssh2::Session::new().unwrap();
    let mut known = session.known_hosts().unwrap();
    known
        .read_file(path, ssh2::KnownHostFileKind::OpenSSH)
        .unwrap();
    known.check_port(host, port, key)
}

/// A saved key is found again by libssh2: the bare host for port 22,
/// `[host]:port` for others; the file and its folder are created private,
/// and a last line without a line break is not glued to the new one.
#[test]
fn saved_host_keys_are_found_in_known_hosts() {
    use super::known_hosts::{append_host_key, host_key_line};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".ssh").join("known_hosts");
    let key = test_host_key();
    let line = host_key_line("example.org", 22, "ssh-ed25519", &key);
    assert_eq!(line, format!("example.org ssh-ed25519 {TEST_HOST_KEY}"));
    append_host_key(&path, &line).unwrap();
    assert!(matches!(
        check(&path, "example.org", 22, &key),
        CheckResult::Match
    ));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
    }

    // Another port, after a line without its line break.
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.trim_end()).unwrap();
    let line = host_key_line("127.0.0.1", 2222, "ssh-ed25519", &key);
    assert!(line.starts_with("[127.0.0.1]:2222 ssh-ed25519 "), "{line}");
    append_host_key(&path, &line).unwrap();
    assert!(matches!(
        check(&path, "127.0.0.1", 2222, &key),
        CheckResult::Match
    ));
    assert!(matches!(
        check(&path, "example.org", 22, &key),
        CheckResult::Match
    ));
    assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 2);
}

/// What `trust_new_host_key` asks, and what each answer does to the file.
#[test]
fn unknown_host_keys_are_asked_about_and_rejected_by_default() {
    use super::connection::trust_new_host_key;
    use crate::credential_prompt::{CredentialRequest, HostKeyAnswer, SecretKind};
    use std::sync::Mutex;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("known_hosts");
    let key = test_host_key();
    let asked: Mutex<Vec<CredentialRequest>> = Mutex::new(Vec::new());
    let answer: Mutex<Option<HostKeyAnswer>> = Mutex::new(None);
    let ask = |req: CredentialRequest| {
        asked.lock().unwrap().push(req);
        answer.lock().unwrap().map(HostKeyAnswer::secret)
    };
    let login = super::SshLogin {
        host: "127.0.0.1",
        port: 2222,
        username: "me",
        password: None,
        key_path: None,
        timeout: Duration::from_secs(1),
        ask: &ask,
        trusted_host_key: None,
    };
    let fingerprint = "SHA256:HKpZ2uqs5STCJLwM6jW4TKd/7QKIv27KAUodHXHh5nU";

    // Refused (Esc, or nobody to ask): not trusted, nothing written.
    assert!(!trust_new_host_key(&login, &path, "ssh-ed25519", &key).unwrap());
    let request = asked.lock().unwrap().pop().unwrap();
    assert_eq!(request.kind, SecretKind::HostKey);
    assert_eq!(
        CredentialRequest::host_key_parts(&request.subject),
        ("127.0.0.1:2222", "ssh-ed25519", fingerprint)
    );
    assert!(!path.exists());

    // Once: trusted, nothing written.
    *answer.lock().unwrap() = Some(HostKeyAnswer::Once);
    assert!(trust_new_host_key(&login, &path, "ssh-ed25519", &key).unwrap());
    assert!(!path.exists());

    // The key accepted once for this connection is not asked about again.
    let trusted = super::SshLogin {
        trusted_host_key: Some(fingerprint),
        ..login
    };
    asked.lock().unwrap().clear();
    *answer.lock().unwrap() = None;
    assert!(trust_new_host_key(&trusted, &path, "ssh-ed25519", &key).unwrap());
    assert!(asked.lock().unwrap().is_empty());

    // Save: trusted and in known_hosts from now on.
    *answer.lock().unwrap() = Some(HostKeyAnswer::Save);
    assert!(trust_new_host_key(&login, &path, "ssh-ed25519", &key).unwrap());
    assert!(matches!(
        check(&path, "127.0.0.1", 2222, &key),
        CheckResult::Match
    ));
}

/// A host key the user accepted once is kept with the login, so the
/// connection's later sessions (terminals, reconnects) trust it without
/// asking; refusing keeps nothing.
#[test]
fn a_host_key_accepted_once_is_remembered_by_the_connection() {
    use crate::credential_prompt::{CredentialRequest, HostKeyAnswer, Secret};
    let mut saved = super::SavedLogin {
        password: None,
        key_path: None,
        timeout: Duration::from_secs(1),
        trusted_host_key: None,
    };
    let request = CredentialRequest::host_key("h:22", "ssh-ed25519", "SHA256:abc");
    saved.remember(&request, Secret::new("no".into()));
    assert_eq!(saved.trusted_host_key, None);
    saved.remember(&request, HostKeyAnswer::Once.secret());
    assert_eq!(saved.trusted_host_key.as_deref(), Some("SHA256:abc"));
    assert!(saved.password.is_none());
}

/// A session is closed as idle only when open, needed by no file or
/// terminal, and unused for the whole delay.
#[test]
fn idle_sessions_are_open_unneeded_and_unused() {
    use super::UseState;
    use std::sync::atomic::Ordering;
    let state = UseState::default();
    state.last_used.store(1_000, Ordering::Relaxed);
    assert!(!state.idle_for(100_000, 30_000), "closed already");
    state.open.store(true, Ordering::Relaxed);
    assert!(state.idle_for(31_000, 30_000));
    assert!(!state.idle_for(30_999, 30_000), "used too recently");
    state.busy.store(1, Ordering::Relaxed);
    assert!(
        !state.idle_for(100_000, 30_000),
        "a transfer or terminal needs it"
    );
}

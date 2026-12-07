//! The Vfs contract and a resumed transfer against a real SSH server
//! (opt-in: `PAIREE_SFTP_TEST=1`, see CONTRIBUTING.md). The server is the
//! container of `docker/docker-compose.yml` unless `PAIREE_SFTP_HOST`,
//! `PAIREE_SFTP_PORT`, `PAIREE_SFTP_USER` and `PAIREE_SFTP_PASSWORD` (or
//! `PAIREE_SFTP_KEY`, a key file) name another one. Every fixture works in
//! a folder of its own below `/tmp` (`PAIREE_SFTP_ROOT`), removed
//! afterwards.

use super::{SharedSshClient, SshLogin};
use crate::fs::vfs::Vfs;
use crate::fs::vfs::contract::{Fixture, TREE, vfs_contract};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn setting(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

/// Trusts the key the test server presents, in a known_hosts file of the
/// tests (the user's own file is never read or written).
fn trust_server(host: &str, port: u16) -> PathBuf {
    let tcp = std::net::TcpStream::connect((host, port)).expect("reach the SFTP test server");
    let mut session = ssh2::Session::new().unwrap();
    session.set_tcp_stream(tcp);
    session.handshake().unwrap();
    let (key, kind) = session.host_key().expect("a host key");
    let mut known = session.known_hosts().unwrap();
    known
        .add(&format!("[{host}]:{port}"), key, "pairee test", kind.into())
        .unwrap();
    let path = tempfile::tempdir().unwrap().keep().join("known_hosts");
    known
        .write_file(&path, ssh2::KnownHostFileKind::OpenSSH)
        .unwrap();
    path
}

/// A logged-in client of the test server.
pub(crate) fn client() -> SharedSshClient {
    let host = setting("PAIREE_SFTP_HOST", "127.0.0.1");
    let port = setting("PAIREE_SFTP_PORT", "2222");
    let port_number: u16 = port.parse().expect("PAIREE_SFTP_PORT");
    super::connection::TEST_KNOWN_HOSTS.get_or_init(|| trust_server(&host, port_number));
    let user = setting("PAIREE_SFTP_USER", "pairee");
    let password = setting("PAIREE_SFTP_PASSWORD", "pairee");
    // A key file instead of the password (a server that only takes keys).
    let key = std::env::var("PAIREE_SFTP_KEY").ok();
    SharedSshClient::connect(&SshLogin {
        host: &host,
        port: port.parse().expect("PAIREE_SFTP_PORT"),
        username: &user,
        password: key.is_none().then_some(password.as_str()),
        key_path: key.as_deref(),
        timeout: Duration::from_secs(20),
        ask: &crate::credential_prompt::nobody,
        trusted_host_key: None,
    })
    .expect("connect to the SFTP test server (is docker compose up?)")
}

/// A folder of its own on the server, removed when dropped.
pub(crate) struct ServerFolder {
    pub vfs: Arc<dyn Vfs>,
    pub path: PathBuf,
}

impl ServerFolder {
    pub(crate) fn new() -> Self {
        let vfs: Arc<dyn Vfs> = Arc::new(client());
        let name = tempfile::Builder::new()
            .prefix("pairee-sftp-")
            .tempdir()
            .unwrap()
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let path = Path::new(&setting("PAIREE_SFTP_ROOT", "/tmp")).join(name);
        vfs.mkdir(&path).unwrap();
        Self { vfs, path }
    }
}

impl Drop for ServerFolder {
    fn drop(&mut self) {
        let _ = self.vfs.remove_all(&self.path);
    }
}

fn fixture() -> Fixture {
    let folder = ServerFolder::new();
    for (rel, body) in TREE {
        let path = folder.path.join(rel);
        if let Some(parent) = path.parent() {
            folder.vfs.mkdir_all(parent);
        }
        folder.vfs.write_file(&path, &mut &body[..]).unwrap();
    }
    Fixture {
        vfs: Arc::clone(&folder.vfs),
        root: folder.path.clone(),
        _dir: tempfile::tempdir().unwrap(),
        empty_folders: true,
        _hold: Some(Box::new(folder)),
    }
}

vfs_contract!(sftp_server, super::fixture);

/// Links list as what they lead to: a link to a folder is a folder (and
/// lists its contents), a link to a file is a file, a broken link a link.
#[test]
fn links_list_as_their_targets() {
    let folder = ServerFolder::new();
    let client = client();
    let (dir, file) = (folder.path.join("dir"), folder.path.join("file.txt"));
    folder.vfs.mkdir(&dir).unwrap();
    folder
        .vfs
        .write_file(&dir.join("inside.txt"), &mut &b"x"[..])
        .unwrap();
    folder.vfs.write_file(&file, &mut &b"hello"[..]).unwrap();
    {
        // `ln -s` on the server: SFTP `symlink` argument order differs
        // between servers.
        let open = client.lock().unwrap();
        let session = &open.session;
        let mut channel = session.channel_session().unwrap();
        let root = folder.path.display();
        channel
            .exec(&format!(
                "cd '{root}' && ln -s dir to_dir && ln -s file.txt to_file && ln -s gone broken"
            ))
            .unwrap();
        // libssh2 waits for the close only once the output ended.
        std::io::Read::read_to_end(&mut channel, &mut Vec::new()).unwrap();
        channel.wait_close().unwrap();
        assert_eq!(channel.exit_status().unwrap(), 0);
    }
    let entries = folder.vfs.list(&folder.path).unwrap();
    let entry = |name: &str| entries.iter().find(|e| e.name == name).unwrap().clone();
    let to_dir = entry("to_dir");
    assert!(to_dir.is_dir && to_dir.is_symlink, "{to_dir:?}");
    let inside = folder.vfs.list(&to_dir.path).unwrap();
    assert!(inside.iter().any(|e| e.name == "inside.txt"));
    let to_file = entry("to_file");
    assert!(
        !to_file.is_dir && to_file.is_symlink && to_file.size == 5,
        "{to_file:?}"
    );
    assert!(!to_dir.broken_link && !to_file.broken_link);
    let broken = entry("broken");
    assert!(
        !broken.is_dir && broken.is_symlink && broken.broken_link,
        "{broken:?}"
    );
}

/// An SFTP connection without a folder opens in the user's home folder.
#[test]
fn home_is_where_the_session_starts() {
    let home = client().home().unwrap();
    assert!(home.is_absolute() && home != Path::new("/"), "{home:?}");
}

/// The passphrase of an encrypted key is asked once per run, not on every
/// connect (needs `PAIREE_SFTP_ENCRYPTED_KEY` and its passphrase in
/// `PAIREE_SFTP_KEY_PASSPHRASE`; skipped without them).
#[test]
fn a_key_passphrase_is_asked_once_per_run() {
    let (Ok(key), Ok(passphrase)) = (
        std::env::var("PAIREE_SFTP_ENCRYPTED_KEY"),
        std::env::var("PAIREE_SFTP_KEY_PASSPHRASE"),
    ) else {
        eprintln!("no PAIREE_SFTP_ENCRYPTED_KEY: skipped");
        return;
    };
    drop(client()); // trusts the server
    let host = setting("PAIREE_SFTP_HOST", "127.0.0.1");
    let port: u16 = setting("PAIREE_SFTP_PORT", "2222").parse().unwrap();
    let user = setting("PAIREE_SFTP_USER", "pairee");
    let asked = std::sync::atomic::AtomicUsize::new(0);
    let ask = |_req: crate::credential_prompt::CredentialRequest| {
        asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Some(crate::credential_prompt::Secret::new(passphrase.clone()))
    };
    for _ in 0..2 {
        SharedSshClient::connect(&SshLogin {
            host: &host,
            port,
            username: &user,
            password: None,
            key_path: Some(&key),
            timeout: Duration::from_secs(20),
            ask: &ask,
            trusted_host_key: None,
        })
        .unwrap();
    }
    assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), 1);
}

/// Runs `command` in `dir` on a terminal of `client` and returns its
/// output and exit code.
fn run(client: &SharedSshClient, dir: &Path, command: &str) -> (String, i32) {
    let size = crate::terminal::pty::PtySize { rows: 24, cols: 80 };
    let mut pty = client.spawn_terminal(dir, command, size).unwrap();
    let mut output = String::new();
    std::io::Read::read_to_string(&mut pty.reader, &mut output).unwrap();
    let code = (pty.exit)().unwrap();
    (output, code)
}

/// Commands run as channels of the panel's own session: no new login
/// (the server sees the same client connection), and the panel's SFTP
/// requests go on while a command runs.
#[test]
fn commands_share_the_panel_session() {
    let folder = ServerFolder::new();
    let client = client();
    let (first, code) = run(&client, &folder.path, "echo $SSH_CONNECTION");
    assert_eq!(code, 0, "{first}");
    let (second, _) = run(&client, &folder.path, "echo $SSH_CONNECTION");
    assert!(!first.trim().is_empty());
    assert_eq!(first.trim(), second.trim(), "one connection");

    let slow = {
        let client = client.clone();
        let dir = folder.path.clone();
        std::thread::spawn(move || run(&client, &dir, "seq 1 50000; sleep 1; echo slept"))
    };
    // Big enough to fill windows and socket buffers while the command
    // writes its output on the same connection.
    let body: Vec<u8> = (0..512 * 1024).map(|i| (i % 251) as u8).collect();
    let file = folder.path.join("during.bin");
    for _ in 0..10 {
        client.write_file(&file, &mut &body[..]).unwrap();
        let mut read = Vec::new();
        std::io::Read::read_to_end(&mut client.open_read(&file).unwrap(), &mut read).unwrap();
        assert!(read == body, "read back what was written");
        client.list(&folder.path).unwrap();
    }
    let (output, code) = slow.join().unwrap();
    assert_eq!(code, 0);
    assert!(output.contains("\n50000\r\n"), "every line arrived");
    assert!(
        output.trim_end().ends_with("slept"),
        "{}",
        &output[output.len() - 40..]
    );
}

/// A closed session (Disconnect, or idle) opens again when used.
#[test]
fn a_closed_session_opens_again_when_used() {
    let folder = ServerFolder::new();
    let client = client();
    assert!(client.is_open());
    client.close();
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while client.is_open() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!client.is_open(), "closed in the background");
    client.list(&folder.path).unwrap();
    assert!(client.is_open());
}

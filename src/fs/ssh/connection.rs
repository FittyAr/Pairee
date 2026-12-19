//! SSH connection and host key verification helpers.

use super::SshLogin;
use super::vfs::io_err;
use crate::config::localization::t;
use crate::credential_prompt::CredentialRequest;
use anyhow::{Context, Result};
use ssh2::Session;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Time allowed to reach the server.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Times the passphrase of a key is asked for before giving up.
pub(crate) const MAX_PASSPHRASE_PROMPTS: usize = 3;
/// libssh2's error for a key file it cannot decrypt (a wrong passphrase),
/// as opposed to the server refusing the key.
const LIBSSH2_ERROR_FILE: std::ffi::c_int = -16;

pub fn open_session(login: &SshLogin<'_>) -> Result<Session> {
    let (host, port) = (login.host, login.port);
    // Every address of the host is tried (an unreachable IPv6 address no
    // longer hides a working IPv4 one); IPv6 literals work as hosts.
    let stream = crate::fs::remote::connect_tcp(host, port, CONNECT_TIMEOUT).map_err(|e| {
        use std::io::ErrorKind as K;
        let key = match e.kind() {
            K::AddrNotAvailable => "error_ssh_no_socket_addr",
            K::TimedOut => "error_ssh_connect_timeout",
            K::ConnectionRefused | K::ConnectionReset => "error_ssh_connect_refused",
            K::HostUnreachable | K::NetworkUnreachable => "error_ssh_connect_unreachable",
            _ => "error_ssh_resolve_host",
        };
        anyhow::Error::new(e).context(t(key).replace("{}", host))
    })?;

    let mut sess = Session::new().context(t("error_ssh_create_session"))?;
    sess.set_tcp_stream(stream);
    // Bound every blocking libssh2 call (handshake, auth, SFTP) so a dead
    // server cannot hang a worker forever. 0 = no limit.
    sess.set_timeout(timeout_millis(login.timeout));
    if let Some(path) = known_hosts_path() {
        super::known_hosts::prefer_known_host_keys(&sess, &path, host, port);
    }
    sess.handshake()
        .map_err(io_err)
        .context(t("error_ssh_handshake_failed"))?;

    verify_host_key(&mut sess, login)?;
    authenticate(&mut sess, login)?;

    Ok(sess)
}

/// libssh2 takes the timeout in milliseconds as `u32`.
pub(super) fn timeout_millis(timeout: Duration) -> u32 {
    u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX)
}

/// Checks the server's host key against `known_hosts`. A key the file
/// does not have is shown to the user (type and SHA256 fingerprint), who
/// may accept it once or save it in the file; a key that differs from the
/// one on file is always refused, as are checks that cannot be made.
fn verify_host_key(sess: &mut Session, login: &SshLogin<'_>) -> Result<()> {
    let (host, port) = (login.host, login.port);
    let Some(path) = known_hosts_path() else {
        log::warn!(
            "Could not determine a known_hosts file path; SSH host key \
             verification is impossible for this connection."
        );
        anyhow::bail!(host_key_message(
            "error_ssh_known_hosts_unavailable",
            host,
            port
        ));
    };
    let mut known_hosts = sess
        .known_hosts()
        .context("Failed to allocate SSH known_hosts handle")?;
    // A missing file knows no host yet: the key is asked about.
    if path.exists()
        && let Err(e) = known_hosts.read_file(&path, ssh2::KnownHostFileKind::OpenSSH)
    {
        log::warn!("Failed to read known_hosts file {path:?}: {e}");
        anyhow::bail!(host_key_message(
            "error_ssh_known_hosts_unavailable",
            host,
            port
        ));
    }

    let (key, key_type) = sess
        .host_key()
        .ok_or_else(|| anyhow::anyhow!("SSH handshake returned no host key"))?;
    let result = known_hosts.check_port(host, port, key);
    if matches!(result, ssh2::CheckResult::Mismatch)
        && let Some((received, known)) =
            super::known_hosts::unknown_key_type(&path, host, port, key_type)
    {
        anyhow::bail!(key_type_message(host, port, received, &known, &path));
    }
    let kind = super::known_hosts::key_type_name(key_type);
    if matches!(result, ssh2::CheckResult::NotFound)
        && let Some(kind) = kind
        && trust_new_host_key(login, &path, kind, key)?
    {
        return Ok(());
    }
    let received = format!(
        "{} {}",
        kind.unwrap_or("?"),
        super::known_hosts::fingerprint(key)
    );
    host_key_verdict(result, host, port, Some(&path), &received)
}

/// A host key `known_hosts` lacks (of type `kind`, raw blob `key`): asks
/// the user whether to trust it, showing its type and fingerprint, unless
/// it is the one they accepted earlier for this connection. `true` when
/// trusted; saving it appends it to the file at `path`.
pub(super) fn trust_new_host_key(
    login: &SshLogin<'_>,
    path: &Path,
    kind: &str,
    key: &[u8],
) -> Result<bool> {
    use super::known_hosts::{append_host_key, fingerprint, host_key_line};
    use crate::credential_prompt::HostKeyAnswer;
    let (host, port) = (login.host, login.port);
    let fingerprint = fingerprint(key);
    if login.trusted_host_key == Some(fingerprint.as_str()) {
        return Ok(true);
    }
    let request = CredentialRequest::host_key(&format!("{host}:{port}"), kind, &fingerprint);
    let answer = (login.ask)(request);
    match answer.as_deref().and_then(|a| HostKeyAnswer::parse(a)) {
        None => Ok(false),
        Some(HostKeyAnswer::Once) => Ok(true),
        Some(HostKeyAnswer::Save) => {
            append_host_key(path, &host_key_line(host, port, kind, key)).with_context(|| {
                t("error_ssh_known_hosts_save").replacen("{}", &path.display().to_string(), 1)
            })?;
            log::info!("Added the {kind} host key of {host}:{port} to {path:?}");
            Ok(true)
        }
    }
}

/// The "known_hosts has only other key types" refusal.
pub(super) fn key_type_message(
    host: &str,
    port: u16,
    received: &str,
    known: &[String],
    path: &Path,
) -> String {
    host_key_message("error_ssh_host_key_type_unknown", host, port)
        .replacen("{}", received, 1)
        .replacen("{}", &known.join(", "), 1)
        .replacen("{}", received, 1)
        .replacen("{}", &path.display().to_string(), 1)
}

/// Turns a `known_hosts` lookup result into the connect decision: only an
/// exact match is accepted; unknown (and not accepted by the user),
/// mismatching or failed checks refuse. `received` is the type and
/// fingerprint of the key the server sent, shown when it changed.
pub(super) fn host_key_verdict(
    result: ssh2::CheckResult,
    host: &str,
    port: u16,
    known_hosts_path: Option<&Path>,
    received: &str,
) -> Result<()> {
    let file = known_hosts_path
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    match result {
        ssh2::CheckResult::Match => Ok(()),
        ssh2::CheckResult::Mismatch => {
            anyhow::bail!(
                host_key_message("error_ssh_host_key_mismatch", host, port)
                    .replacen("{}", received, 1)
                    .replacen("{}", &file, 1)
            );
        }
        ssh2::CheckResult::NotFound => {
            anyhow::bail!(
                host_key_message("error_ssh_host_key_unknown", host, port).replacen("{}", &file, 1)
            );
        }
        ssh2::CheckResult::Failure => {
            anyhow::bail!(host_key_message(
                "error_ssh_host_key_check_failed",
                host,
                port
            ));
        }
    }
}

/// The message under `key` with its first `{}` set to `host:port`.
fn host_key_message(key: &str, host: &str, port: u16) -> String {
    t(key).replacen("{}", &format!("{host}:{port}"), 1)
}

/// Logs in with, in order: the connection's key file (its passphrase is
/// the password, or asked for when the key is encrypted and none was
/// given), the password, ssh-agent, the default keys in `~/.ssh` and
/// finally a password asked from the user (`login.ask`).
fn authenticate(sess: &mut Session, login: &SshLogin<'_>) -> Result<()> {
    let username = login.username;
    if let Some(path) = login
        .key_path
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(Path::new)
    {
        // A key that was asked for but is not there is an error, not a
        // reason to try the password or the default keys instead. A folder
        // (often the server folder typed in the wrong field) is no key.
        if !path.is_file() {
            anyhow::bail!(t("error_ssh_key_missing").replacen(
                "{}",
                &path.display().to_string(),
                1
            ));
        }
        return key_login(sess, login, path, login.password)
            .context(t("error_ssh_key_auth_failed"));
    }
    if let Some(pass) = login.password {
        return sess
            .userauth_password(username, pass)
            .map_err(io_err)
            .context(t("error_ssh_password_auth_failed"));
    }
    if sess.userauth_agent(username).is_ok() {
        return Ok(());
    }
    for key in crate::credential_prompt::key::default_key_paths() {
        if key.exists() && key_login(sess, login, &key, None).is_ok() {
            return Ok(());
        }
    }
    let accepts_password = sess
        .auth_methods(username)
        .is_ok_and(|methods| methods.split(',').any(|m| m == "password"));
    if accepts_password {
        let subject = crate::fs::remote::user_at_host(username, login.host);
        if let Some(pass) = (login.ask)(CredentialRequest::password(subject)) {
            return sess
                .userauth_password(username, &pass)
                .map_err(io_err)
                .context(t("error_ssh_password_auth_failed"));
        }
    }
    anyhow::bail!(t("error_ssh_auth_failed"))
}

/// Public key login with the key file at `path`. An encrypted key uses
/// `passphrase`, else the one that unlocked it earlier in this run, else
/// one asked from the user; a wrong passphrase is asked again, up to
/// [`MAX_PASSPHRASE_PROMPTS`] times. The passphrase that works is kept for
/// the rest of the run (see [`key::remember_passphrase`]).
fn key_login(
    sess: &Session,
    login: &SshLogin<'_>,
    path: &Path,
    passphrase: Option<&str>,
) -> Result<()> {
    use crate::credential_prompt::key;
    let username = login.username;
    if !key::is_encrypted(path) {
        return Ok(sess
            .userauth_pubkey_file(username, None, path, None)
            .map_err(io_err)?);
    }
    let try_key = |secret: &str| {
        let result = sess.userauth_pubkey_file(username, None, path, Some(secret));
        if result.is_ok() {
            key::remember_passphrase(path, secret);
        }
        result
    };
    let mut request = CredentialRequest::passphrase(path);
    if let Some(given) = passphrase {
        match try_key(given) {
            Ok(()) => return Ok(()),
            Err(e) if wrong_passphrase(&e) => request = request.again(),
            Err(_) => {}
        }
    }
    if let Some(remembered) = key::remembered_passphrase(path)
        && passphrase != Some(remembered.as_str())
    {
        match try_key(&remembered) {
            Ok(()) => return Ok(()),
            // The key was given another passphrase meanwhile.
            Err(e) if wrong_passphrase(&e) => key::forget_passphrase(path),
            Err(_) => {}
        }
    }
    with_prompts(login.ask, request, MAX_PASSPHRASE_PROMPTS, |asked| {
        try_key(asked).map_err(|e| (wrong_passphrase(&e), io_err(e).into()))
    })
}

/// Whether `error` says the key file could not be decrypted.
fn wrong_passphrase(error: &ssh2::Error) -> bool {
    error.code() == ssh2::ErrorCode::Session(LIBSSH2_ERROR_FILE)
}

/// Asks `request` and hands the answer to `attempt`, asking again (marked
/// as a retry) while it fails with `(true, _)`, at most `prompts` times.
/// Cancelling the prompt ends with the "cancelled" error.
pub(crate) fn with_prompts(
    ask: crate::credential_prompt::Ask<'_>,
    mut request: CredentialRequest,
    prompts: usize,
    mut attempt: impl FnMut(&str) -> std::result::Result<(), (bool, anyhow::Error)>,
) -> Result<()> {
    let mut last = None;
    for _ in 0..prompts {
        let asked = ask(request.clone())
            .ok_or_else(|| anyhow::anyhow!(t("credential_prompt_cancelled")))?;
        match attempt(&asked) {
            Ok(()) => return Ok(()),
            Err((true, e)) => {
                last = Some(e);
                request = request.again();
            }
            Err((false, e)) => return Err(e),
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!(t("credential_prompt_cancelled"))))
}

/// Environment variable holding the user's home directory.
#[cfg(target_os = "windows")]
const HOME_VAR: &str = "USERPROFILE";
#[cfg(not(target_os = "windows"))]
const HOME_VAR: &str = "HOME";

fn known_hosts_path() -> Option<PathBuf> {
    #[cfg(all(test, pairee_sftp_test))]
    if let Some(path) = TEST_KNOWN_HOSTS.get() {
        return Some(path.clone());
    }
    known_hosts_path_in(std::env::var_os(HOME_VAR))
}

/// The known_hosts file of the opt-in tests against a real server (it
/// holds the test container's key, never the user's own file).
#[cfg(all(test, pairee_sftp_test))]
pub(crate) static TEST_KNOWN_HOSTS: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// `<home>/.ssh/known_hosts`, or `None` when the home directory is unknown.
pub(super) fn known_hosts_path_in(home: Option<std::ffi::OsString>) -> Option<PathBuf> {
    home.filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".ssh").join("known_hosts"))
}

#[cfg(test)]
mod timeout_tests {
    use super::timeout_millis;
    use std::time::Duration;

    #[test]
    fn a_wrong_passphrase_is_asked_again_a_bounded_number_of_times() {
        use super::{CredentialRequest, MAX_PASSPHRASE_PROMPTS, with_prompts};
        use crate::credential_prompt::Secret;
        use std::sync::Mutex;
        let asked: Mutex<Vec<bool>> = Mutex::new(Vec::new());
        let ask = |req: CredentialRequest| {
            asked.lock().unwrap().push(req.retry);
            Some(Secret::new(format!("try{}", asked.lock().unwrap().len())))
        };
        let request = CredentialRequest::passphrase(std::path::Path::new("k"));
        // Right on the second try.
        let result = with_prompts(&ask, request.clone(), MAX_PASSPHRASE_PROMPTS, |p| {
            if p == "try2" {
                Ok(())
            } else {
                Err((true, anyhow::anyhow!("wrong")))
            }
        });
        assert!(result.is_ok());
        assert_eq!(*asked.lock().unwrap(), [false, true]);
        // Always wrong: gives up after the last prompt.
        asked.lock().unwrap().clear();
        let result = with_prompts(&ask, request.clone(), MAX_PASSPHRASE_PROMPTS, |_| {
            Err((true, anyhow::anyhow!("wrong")))
        });
        assert!(result.is_err());
        assert_eq!(asked.lock().unwrap().len(), MAX_PASSPHRASE_PROMPTS);
        // Another failure (the server refused the key): no new prompt.
        asked.lock().unwrap().clear();
        let result = with_prompts(&ask, request, MAX_PASSPHRASE_PROMPTS, |_| {
            Err((false, anyhow::anyhow!("refused")))
        });
        assert!(result.is_err());
        assert_eq!(asked.lock().unwrap().len(), 1);
    }

    /// A configured key file that does not exist is an error: it does not
    /// quietly fall back to the password or the default keys.
    #[test]
    fn a_missing_key_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("no_such_key");
        let ask =
            |_: super::CredentialRequest| -> Option<crate::credential_prompt::Secret> { None };
        let login = crate::fs::ssh::SshLogin {
            host: "example.invalid",
            port: 22,
            username: "me",
            password: Some("pw"),
            key_path: missing.to_str(),
            timeout: Duration::from_secs(1),
            ask: &ask,
            trusted_host_key: None,
        };
        let mut session = ssh2::Session::new().unwrap();
        let err = super::authenticate(&mut session, &login).unwrap_err();
        assert!(err.to_string().contains("no_such_key"), "{err}");

        // A folder (the server folder typed in Key Path) is no key either.
        let folder = dir.path().to_str();
        let login = crate::fs::ssh::SshLogin {
            key_path: folder,
            ..login
        };
        let err = super::authenticate(&mut session, &login).unwrap_err();
        assert!(err.to_string().contains("Key Path"), "{err}");
    }

    #[test]
    fn timeout_is_clamped_to_u32_millis() {
        assert_eq!(timeout_millis(Duration::from_secs(30)), 30_000);
        assert_eq!(timeout_millis(Duration::ZERO), 0);
        assert_eq!(timeout_millis(Duration::from_secs(u64::MAX / 2)), u32::MAX);
    }
}

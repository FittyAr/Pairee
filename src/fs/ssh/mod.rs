//! SSH client and shared handle for remote operations.
//!
//! Every method here performs network I/O: call them only from background
//! jobs / transfer workers, never from the UI thread. Display data (host,
//! user) lives outside the mutex so the UI can show it without locking.
//!
//! One connection serves everything of a panel: its SFTP requests, the
//! files transfers read and write, and the commands of its command line
//! (each a channel of the same session, see [`pty`]). All of them take the
//! client's lock for each call, which keeps libssh2 (one session, several
//! threads) consistent. The session can be closed ([`SharedSshClient::close`]:
//! *Disconnect*, or [`close_idle`] once no panel shows it) and is opened
//! again with the saved login on the next use.

mod connection;
mod known_hosts;
mod pty;
#[cfg(all(test, pairee_sftp_test))]
pub(crate) mod server_tests;
mod sftp_ops;
#[cfg(test)]
mod tests;
mod vfs;

use crate::config::localization::t;
use crate::credential_prompt::{Ask, Secret};
use crate::lock::LockExt;
use anyhow::Result;
use ssh2::{Session, Sftp};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Default timeout for blocking libssh2 calls (see `ssh_timeout_secs`).
pub const DEFAULT_SSH_TIMEOUT_SECS: u64 = 30;

pub struct SshClient {
    /// Kept alive for the lifetime of the SFTP channel.
    pub session: Session,
    pub sftp: Sftp,
}

/// Where to connect and how to log in.
pub struct SshLogin<'a> {
    pub host: &'a str,
    pub port: u16,
    pub username: &'a str,
    /// The password, also the passphrase of an encrypted `key_path`.
    pub password: Option<&'a str>,
    pub key_path: Option<&'a str>,
    pub timeout: Duration,
    /// Asks the user for a missing password or key passphrase, and whether
    /// to trust a host key `known_hosts` lacks.
    pub ask: Ask<'a>,
    /// The SHA256 fingerprint of a host key the user accepted for this
    /// connection only: trusted again without asking (a new session of
    /// the same connection, see [`SharedSshClient::open_session`]).
    pub trusted_host_key: Option<&'a str>,
}

/// Connection identity, readable without locking the client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshInfo {
    pub host: String,
    pub port: u16,
    pub username: String,
}

#[derive(Clone)]
pub struct SharedSshClient {
    /// The open session, `None` once closed (opened again on next use).
    inner: Arc<Mutex<Option<SshClient>>>,
    info: Arc<SshInfo>,
    /// What it takes to open the session again after the server dropped it.
    login: Arc<SavedLogin>,
    use_state: Arc<UseState>,
    /// The server takes SFTP `symlink` in the argument order libssh2 sends
    /// ([`takes_libssh2_symlink_order`]): links can be created on it.
    makes_links: bool,
}

/// Whether the server that sent `banner` reads SFTP `symlink` requests
/// as libssh2 writes them (target, then link). OpenSSH's `sftp-server`
/// does (it swapped the two fields of the draft, and libssh2 follows it);
/// other servers may follow the draft and would create the link at the
/// target's path, so links are only created on OpenSSH.
fn takes_libssh2_symlink_order(banner: &str) -> bool {
    banner.contains("OpenSSH")
}

/// How a client is being used, readable without its lock.
#[derive(Default)]
struct UseState {
    /// When it was last used ([`now_millis`]).
    last_used: AtomicU64,
    /// Open remote files and running terminals: they need the session.
    busy: AtomicUsize,
    /// Whether a session is open.
    open: AtomicBool,
}

impl UseState {
    /// Whether the session is open, nothing needs it and it was not used
    /// for `idle_ms` until `now`.
    fn idle_for(&self, now: u64, idle_ms: u64) -> bool {
        self.open.load(Ordering::Relaxed)
            && self.busy.load(Ordering::Relaxed) == 0
            && now.saturating_sub(self.last_used.load(Ordering::Relaxed)) >= idle_ms
    }
}

/// Milliseconds since the first call (a monotonic clock for [`UseState`]).
fn now_millis() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let start = START.get_or_init(std::time::Instant::now);
    u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// What [`close_idle`] needs of a client without holding it alive.
struct Registered {
    inner: std::sync::Weak<Mutex<Option<SshClient>>>,
    use_state: std::sync::Weak<UseState>,
}

/// The clients connected in this run, to find the idle ones.
static REGISTERED: Mutex<Vec<Registered>> = Mutex::new(Vec::new());

/// Closes the sessions of clients that no panel shows (`shown` holds the
/// [`SharedSshClient::id`]s of those that are), that nothing is reading,
/// writing or running on and that were not used for `idle`. They open
/// again by themselves when used. Never blocks: the closing happens on a
/// thread of its own. Returns how many were closed.
pub fn close_idle(shown: &std::collections::HashSet<usize>, idle: Duration) -> usize {
    let mut registered = REGISTERED.lock_safe();
    registered.retain(|r| r.inner.strong_count() > 0);
    let now = now_millis();
    let idle_ms = u64::try_from(idle.as_millis()).unwrap_or(u64::MAX);
    let mut closed = 0;
    for r in registered.iter() {
        let (Some(inner), Some(use_state)) = (r.inner.upgrade(), r.use_state.upgrade()) else {
            continue;
        };
        let id = Arc::as_ptr(&inner).addr();
        if !shown.contains(&id) && use_state.idle_for(now, idle_ms) {
            close_in_background(inner, use_state, Some(now));
            closed += 1;
        }
    }
    closed
}

/// Closes the session of `inner` on a thread of its own (dropping it may
/// wait for the server). `idle_since`: close only if it was not used after
/// that moment meanwhile. The SFTP channel is closed under the client's
/// lock (so no terminal pump sees the session in another mode), and a
/// session no file or terminal needs is ended with `SSH_MSG_DISCONNECT`.
fn close_in_background(
    inner: Arc<Mutex<Option<SshClient>>>,
    use_state: Arc<UseState>,
    idle_since: Option<u64>,
) {
    let close = move || {
        let mut guard = inner.lock_safe();
        let used_since =
            idle_since.is_some_and(|at| use_state.last_used.load(Ordering::Relaxed) > at);
        if used_since {
            return;
        }
        let Some(client) = guard.take() else {
            return;
        };
        use_state.open.store(false, Ordering::Relaxed);
        if use_state.busy.load(Ordering::Relaxed) == 0 {
            let _ =
                client
                    .session
                    .disconnect(Some(ssh2::DisconnectCode::ByApplication), "bye", None);
        }
        drop(client);
        log::debug!("SSH session closed");
    };
    if std::thread::Builder::new()
        .name("pairee-ssh-close".into())
        .spawn(close)
        .is_err()
    {
        log::warn!("Could not start the thread that closes an SSH session");
    }
}

/// The parts of an [`SshLogin`] kept for [`SharedSshClient::open_session`].
struct SavedLogin {
    password: Option<zeroize::Zeroizing<String>>,
    key_path: Option<String>,
    timeout: Duration,
    /// See [`SshLogin::trusted_host_key`].
    trusted_host_key: Option<String>,
}

impl SavedLogin {
    /// Keeps the answer the user gave to `request` (the one that logged
    /// in): a password, the passphrase of the key it names, or the host key
    /// they trusted.
    fn remember(&mut self, request: &crate::credential_prompt::CredentialRequest, secret: Secret) {
        use crate::credential_prompt::{CredentialRequest, HostKeyAnswer, SecretKind};
        match request.kind {
            SecretKind::Password => self.password = Some(secret),
            SecretKind::Passphrase => {
                self.key_path = Some(request.subject.clone());
                self.password = Some(secret);
            }
            SecretKind::HostKey if HostKeyAnswer::parse(&secret).is_some() => {
                let (_, _, fingerprint) = CredentialRequest::host_key_parts(&request.subject);
                self.trusted_host_key = Some(fingerprint.to_string());
            }
            SecretKind::HostKey | SecretKind::Certificate => {}
        }
    }
}

impl std::fmt::Debug for SharedSshClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedSshClient")
            .field("host", &self.info.host)
            .field("port", &self.info.port)
            .field("username", &self.info.username)
            .finish()
    }
}

impl SharedSshClient {
    pub fn is_same_server(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// Identity of the connection (equal for clones of one client).
    pub fn id(&self) -> usize {
        Arc::as_ptr(&self.inner).addr()
    }

    pub fn info(&self) -> &SshInfo {
        &self.info
    }

    /// Exclusive access to the session, opened again (with the saved login,
    /// never asking) when it was closed. Marks the client as used.
    pub fn lock(&self) -> Result<MappedClient<'_>> {
        let mut guard = self.inner.lock_safe();
        if guard.is_none() {
            *guard = Some(self.open_client()?);
            self.use_state.open.store(true, Ordering::Relaxed);
            log::debug!("SSH session of {} opened again", self.info.host);
        }
        self.touch();
        Ok(MappedClient(guard))
    }

    /// The lock alone, open or not: the pumps of terminals and the files of
    /// transfers hold it around each call on their own session.
    fn lock_raw(&self) -> MutexGuard<'_, Option<SshClient>> {
        let guard = self.inner.lock_safe();
        self.touch();
        guard
    }

    fn touch(&self) {
        self.use_state
            .last_used
            .store(now_millis(), Ordering::Relaxed);
    }

    /// Counts a file or terminal that needs the session until the returned
    /// guard is dropped (idle sessions are not closed under it).
    fn busy(&self) -> BusyGuard {
        self.use_state.busy.fetch_add(1, Ordering::Relaxed);
        BusyGuard(Arc::clone(&self.use_state))
    }

    /// Whether a session is open now (closed: it opens on the next use).
    pub fn is_open(&self) -> bool {
        self.use_state.open.load(Ordering::Relaxed)
    }

    /// Closes the session (*Disconnect*), in the background: files being
    /// copied and commands running keep it until they end; anything else
    /// opens it again when used.
    pub fn close(&self) {
        close_in_background(Arc::clone(&self.inner), Arc::clone(&self.use_state), None);
    }

    /// Connects, verifies the host key and authenticates. Blocking calls on
    /// the session time out after `login.timeout` (0 disables the limit).
    /// A password or key passphrase the user typed at a prompt, and a host
    /// key they accepted, are kept with the login, so the session can be
    /// opened again without asking (see [`Self::open_session`]).
    pub fn connect(login: &SshLogin<'_>) -> Result<Self> {
        let asked = std::sync::Mutex::new(Vec::new());
        let remember = |request: crate::credential_prompt::CredentialRequest| {
            let answer = (login.ask)(request.clone());
            if let Some(secret) = &answer {
                asked.lock_safe().push((request, secret.clone()));
            }
            answer
        };
        let session = connection::open_session(&SshLogin {
            ask: &remember,
            ..*login
        })?;
        let sftp = session
            .sftp()
            .map_err(|e| anyhow::anyhow!("{}: {}", t("error_ssh_init_sftp"), e.message()))?;
        let makes_links = session.banner().is_some_and(takes_libssh2_symlink_order);
        let mut saved = SavedLogin {
            password: login
                .password
                .map(|p| zeroize::Zeroizing::new(p.to_string())),
            key_path: login.key_path.map(str::to_string),
            timeout: login.timeout,
            trusted_host_key: login.trusted_host_key.map(str::to_string),
        };
        for (request, secret) in asked.into_inner().unwrap_or_else(|e| e.into_inner()) {
            saved.remember(&request, secret);
        }

        let client = Self {
            inner: Arc::new(Mutex::new(Some(SshClient { session, sftp }))),
            info: Arc::new(SshInfo {
                host: login.host.to_string(),
                port: login.port,
                username: login.username.to_string(),
            }),
            login: Arc::new(saved),
            use_state: Arc::default(),
            makes_links,
        };
        client.use_state.open.store(true, Ordering::Relaxed);
        client.touch();
        REGISTERED.lock_safe().push(Registered {
            inner: Arc::downgrade(&client.inner),
            use_state: Arc::downgrade(&client.use_state),
        });
        Ok(client)
    }

    /// A new, separate session to the same server with the saved login
    /// (terminals run on their own session so they never hold up the SFTP
    /// one). Never asks the user.
    pub(crate) fn open_session(&self) -> Result<Session> {
        let info = &self.info;
        let saved = &self.login;
        let ask = |_: crate::credential_prompt::CredentialRequest| -> Option<crate::credential_prompt::Secret> { None };
        connection::open_session(&SshLogin {
            host: &info.host,
            port: info.port,
            username: &info.username,
            password: saved.password.as_ref().map(|p| p.as_str()),
            key_path: saved.key_path.as_deref(),
            timeout: saved.timeout,
            ask: &ask,
            trusted_host_key: saved.trusted_host_key.as_deref(),
        })
    }

    /// A new session with its SFTP channel, with the saved login.
    fn open_client(&self) -> Result<SshClient> {
        let session = self.open_session()?;
        let sftp = session
            .sftp()
            .map_err(|e| anyhow::anyhow!("{}: {}", t("error_ssh_init_sftp"), e.message()))?;
        Ok(SshClient { session, sftp })
    }

    /// Opens the session again in place (every clone of the client sees the
    /// new one), with the saved login: a login that failed here reports the
    /// original error.
    fn reconnect(&self) -> Result<()> {
        let client = self.open_client()?;
        *self.lock_raw() = Some(client);
        self.use_state.open.store(true, Ordering::Relaxed);
        Ok(())
    }
}

/// The locked, open session of a [`SharedSshClient`].
pub struct MappedClient<'a>(MutexGuard<'a, Option<SshClient>>);

impl std::ops::Deref for MappedClient<'_> {
    type Target = SshClient;

    fn deref(&self) -> &SshClient {
        self.0.as_ref().expect("opened by SharedSshClient::lock")
    }
}

/// See [`SharedSshClient::busy`].
struct BusyGuard(Arc<UseState>);

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.busy.fetch_sub(1, Ordering::Relaxed);
        self.0.last_used.store(now_millis(), Ordering::Relaxed);
    }
}

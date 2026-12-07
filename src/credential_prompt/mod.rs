//! Credential requests: a background network job (an SSH/SFTP login, a
//! Git fetch with an encrypted key, an FTP / WebDAV / S3 connection
//! without a stored password) asks the user for a secret and waits for the
//! answer, while the UI thread keeps running.
//!
//! The job calls [`Asker::ask`] on the asker of the state that started it:
//! the request travels over a channel to the UI, which shows a prompt
//! dialog (see `app::credential_requests`) and sends the answer back; Esc,
//! closing the dialog or quitting answers `None` and the job gives up.
//! Nothing here knows about the UI, and there is no process-wide asker:
//! jobs without one (tests, subcommands) use [`nobody`], which answers
//! `None` at once.
//!
//! Asking from the UI thread itself would wait forever for a dialog that
//! can never be painted, so such requests are refused (`None`).

pub mod key;

/// A password, passphrase or secret key held in memory: its bytes are
/// overwritten when it is dropped (best effort: copies the OS, the
/// terminal or a library made are out of reach).
pub type Secret = zeroize::Zeroizing<String>;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, channel as std_channel, sync_channel};
use std::thread::ThreadId;

/// What kind of secret is asked for (it decides the prompt's wording).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    /// A login password (or an S3 secret key).
    Password,
    /// The passphrase of an encrypted private key file.
    Passphrase,
    /// Whether to trust a server certificate the system does not (TLS);
    /// any answer trusts it, `None` refuses.
    Certificate,
    /// Whether to trust an SSH host key that is not in `known_hosts`: the
    /// answer is a [`HostKeyAnswer`], `None` refuses.
    HostKey,
}

/// How the user trusts an unknown SSH host key (the answer of a
/// [`SecretKind::HostKey`] request; refusing answers `None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKeyAnswer {
    /// For this connection only (`known_hosts` is left alone).
    Once,
    /// Added to `known_hosts`, so it is trusted from now on.
    Save,
}

impl HostKeyAnswer {
    fn as_str(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Save => "save",
        }
    }

    /// The answer as it travels back to the job.
    pub fn secret(self) -> Secret {
        Secret::new(self.as_str().to_string())
    }

    /// The answer an asked job got (`None`: not a host key answer).
    pub fn parse(answer: &str) -> Option<Self> {
        [Self::Once, Self::Save]
            .into_iter()
            .find(|a| a.as_str() == answer)
    }
}

/// A request for one secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialRequest {
    pub kind: SecretKind,
    /// What the secret is for: `user@host` or the key file path.
    pub subject: String,
    /// The previous answer was wrong (the prompt says so).
    pub retry: bool,
}

impl CredentialRequest {
    pub fn password(subject: impl Into<String>) -> Self {
        Self {
            kind: SecretKind::Password,
            subject: subject.into(),
            retry: false,
        }
    }

    /// The same request after a wrong answer.
    pub fn again(self) -> Self {
        Self {
            retry: true,
            ..self
        }
    }

    /// Asks whether to trust the certificate of `server` (`host:port`)
    /// with SHA-256 `fingerprint`.
    pub fn certificate(server: &str, fingerprint: &str) -> Self {
        Self {
            kind: SecretKind::Certificate,
            subject: format!("{server}\n{fingerprint}"),
            retry: false,
        }
    }

    /// Asks whether to trust the SSH host key of `server` (`host:port`),
    /// of type `key_type` (`ssh-ed25519`...) with `fingerprint`
    /// (`SHA256:...`), which `known_hosts` does not have.
    pub fn host_key(server: &str, key_type: &str, fingerprint: &str) -> Self {
        Self {
            kind: SecretKind::HostKey,
            subject: format!("{server}\n{key_type}\n{fingerprint}"),
            retry: false,
        }
    }

    /// Server, key type and fingerprint of a [`Self::host_key`] request.
    pub fn host_key_parts(subject: &str) -> (&str, &str, &str) {
        let mut parts = subject.splitn(3, '\n');
        let mut next = || parts.next().unwrap_or_default();
        (next(), next(), next())
    }

    pub fn passphrase(key: &std::path::Path) -> Self {
        Self {
            kind: SecretKind::Passphrase,
            subject: key.display().to_string(),
            retry: false,
        }
    }
}

/// How a login asks the user for a secret (`None`: cancelled or nobody to
/// ask). Connections and Git network jobs get it from whoever started them.
pub type Ask<'a> = &'a (dyn Fn(CredentialRequest) -> Option<Secret> + Sync);

/// A request waiting for the user, with the way back to the job.
#[derive(Debug)]
pub struct Pending {
    pub id: u64,
    pub request: CredentialRequest,
    reply: SyncSender<Option<Secret>>,
}

impl Pending {
    /// Sends the answer (`None`: cancelled) to the waiting job.
    pub fn answer(self, secret: Option<Secret>) {
        // The job may have given up already; nothing to do then.
        let _ = self.reply.send(secret);
    }
}

/// The asking half, cheap to clone into background jobs.
#[derive(Debug, Clone)]
pub struct Asker {
    tx: Sender<Pending>,
    wake: fn(),
    ui_thread: Option<ThreadId>,
    next_id: Arc<AtomicU64>,
}

impl Asker {
    /// The same asker, refusing requests made from the calling thread (the
    /// one that answers them).
    pub fn answered_on_this_thread(mut self) -> Self {
        self.ui_thread = Some(std::thread::current().id());
        self
    }

    /// Asks the user and blocks until the answer comes (`None`: cancelled,
    /// or nobody is listening anymore).
    pub fn ask(&self, request: CredentialRequest) -> Option<Secret> {
        if self.ui_thread == Some(std::thread::current().id()) {
            tracing::warn!("credential request from the UI thread refused");
            return None;
        }
        let (reply, answer) = sync_channel(1);
        let pending = Pending {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            request,
            reply,
        };
        self.tx.send(pending).ok()?;
        (self.wake)();
        answer.recv().ok().flatten()
    }
}

/// The answering half, polled by the UI thread.
#[derive(Debug)]
pub struct Inbox {
    rx: Receiver<Pending>,
}

impl Inbox {
    /// The next request that arrived, if any (never blocks).
    pub fn try_next(&self) -> Option<Pending> {
        self.rx.try_recv().ok()
    }
}

/// A connected asker / inbox pair; `wake` is called after every request
/// so the event loop notices it without waiting for input.
pub fn channel(wake: fn()) -> (Asker, Inbox) {
    let (tx, rx) = std_channel();
    let asker = Asker {
        tx,
        wake,
        ui_thread: None,
        next_id: Arc::new(AtomicU64::new(1)),
    };
    (asker, Inbox { rx })
}

/// The answer when nobody can be asked: always cancelled.
pub fn nobody(_request: CredentialRequest) -> Option<Secret> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_wake() {}

    #[test]
    fn a_job_gets_the_answer_the_ui_sends() {
        let (asker, inbox) = channel(no_wake);
        let job = std::thread::spawn(move || asker.ask(CredentialRequest::password("me@host")));
        let pending = loop {
            if let Some(p) = inbox.try_next() {
                break p;
            }
            std::thread::yield_now();
        };
        assert_eq!(pending.request, CredentialRequest::password("me@host"));
        pending.answer(Some(Secret::new("pw".into())));
        assert_eq!(
            job.join().unwrap().as_deref().map(String::as_str),
            Some("pw")
        );
    }

    #[test]
    fn cancelling_or_dropping_the_request_answers_none() {
        let (asker, inbox) = channel(no_wake);
        let job = std::thread::spawn({
            let asker = asker.clone();
            move || asker.ask(CredentialRequest::passphrase(std::path::Path::new("k")))
        });
        let pending = loop {
            if let Some(p) = inbox.try_next() {
                break p;
            }
            std::thread::yield_now();
        };
        assert_eq!(pending.request.kind, SecretKind::Passphrase);
        drop(pending);
        assert_eq!(job.join().unwrap(), None);
        drop(inbox);
        assert_eq!(asker.ask(CredentialRequest::password("x")), None);
    }

    #[test]
    fn host_key_requests_carry_the_key_and_answers_round_trip() {
        let request = CredentialRequest::host_key("h:2222", "ssh-ed25519", "SHA256:x/y+z");
        assert_eq!(request.kind, SecretKind::HostKey);
        assert_eq!(
            CredentialRequest::host_key_parts(&request.subject),
            ("h:2222", "ssh-ed25519", "SHA256:x/y+z")
        );
        for answer in [HostKeyAnswer::Once, HostKeyAnswer::Save] {
            assert_eq!(HostKeyAnswer::parse(&answer.secret()), Some(answer));
        }
        assert_eq!(HostKeyAnswer::parse(""), None);
        assert_eq!(HostKeyAnswer::parse("yes"), None);
    }

    #[test]
    fn the_answering_thread_cannot_ask_itself() {
        let (asker, inbox) = channel(no_wake);
        let asker = asker.answered_on_this_thread();
        assert_eq!(asker.ask(CredentialRequest::password("x")), None);
        assert!(inbox.try_next().is_none());
    }
}

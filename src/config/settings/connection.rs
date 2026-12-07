//! Saved remote connections (`[[connections]]` in `config.toml`): SFTP,
//! FTP, FTPS, WebDAV and S3. Older releases wrote SSH-only
//! `[[ssh_presets]]`; they are read as SFTP connections and written back as
//! `[[connections]]`. Passwords and secret keys live in the system keyring
//! (see `config::credentials`), never here unless the user opted in.

use serde::{Deserialize, Serialize};

/// The protocol of a saved connection.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RemoteKind {
    /// SSH File Transfer Protocol (the only kind older releases had).
    #[default]
    Sftp,
    Ftp,
    /// FTP with explicit TLS (`AUTH TLS`).
    Ftps,
    /// WebDAV over plain HTTP.
    WebDav,
    /// WebDAV over HTTPS.
    WebDavs,
    /// Amazon S3 and compatible object stores.
    S3,
}

impl RemoteKind {
    /// Every kind, in the order the connection dialog cycles through them.
    pub const ALL: [Self; 6] = [
        Self::Sftp,
        Self::Ftp,
        Self::Ftps,
        Self::WebDav,
        Self::WebDavs,
        Self::S3,
    ];

    /// The port a server of this kind listens on by default (`None`: the
    /// endpoint decides, S3).
    pub fn default_port(self) -> Option<u16> {
        match self {
            Self::Sftp => Some(22),
            Self::Ftp | Self::Ftps => Some(21),
            Self::WebDav => Some(80),
            Self::WebDavs => Some(443),
            Self::S3 => None,
        }
    }

    /// Translation key of the protocol name.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Sftp => "remote_kind_sftp",
            Self::Ftp => "remote_kind_ftp",
            Self::Ftps => "remote_kind_ftps",
            Self::WebDav => "remote_kind_webdav",
            Self::WebDavs => "remote_kind_webdavs",
            Self::S3 => "remote_kind_s3",
        }
    }

    /// Translation key of the name in the connection dialog's protocol
    /// field, which spells out that SFTP is the SSH one.
    pub fn picker_label_key(self) -> &'static str {
        match self {
            Self::Sftp => "remote_kind_sftp_ssh",
            other => other.label_key(),
        }
    }

    /// URL scheme of the backend (see `fs::remote::connect`).
    pub fn scheme(self) -> &'static str {
        match self {
            Self::Sftp => "sftp",
            Self::Ftp => "ftp",
            Self::Ftps => "ftps",
            Self::WebDav => "webdav",
            Self::WebDavs => "webdavs",
            Self::S3 => "s3",
        }
    }

    /// The next (`forward`) or previous kind, wrapping around.
    pub fn cycle(self, forward: bool) -> Self {
        let len = Self::ALL.len();
        let idx = Self::ALL.iter().position(|k| *k == self).unwrap_or(0);
        let next = if forward {
            (idx + 1) % len
        } else {
            (idx + len - 1) % len
        };
        Self::ALL[next]
    }
}

/// One saved connection.
///
/// For S3, `host` is the bucket, `username` / `password` the access key and
/// secret key, `path` the key prefix and `options` the endpoint settings
/// (`endpoint=https://…&region=…&path_style=true`).
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Connection {
    pub name: String,
    /// Unique, stable key of the connection (its keyring entry): names
    /// may repeat in a hand-edited file and change on rename. Assigned on
    /// load or when the connection is first saved.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Older `[[ssh_presets]]` entries have no kind: SFTP.
    #[serde(default)]
    pub kind: RemoteKind,
    pub host: String,
    /// Empty: the kind's default port.
    #[serde(default)]
    pub port: String,
    #[serde(default)]
    pub username: String,
    /// The password (or S3 secret key). Kept in the keyring: only present
    /// in `config.toml` with `[security] passwords_in_config`.
    #[serde(default)]
    pub password: Option<crate::credential_prompt::Secret>,
    /// Save the password (or key passphrase, or S3 secret key) with the
    /// connection: in the system keyring, or in this file with
    /// `[security] passwords_in_config` when there is no keyring. Off: it
    /// is never stored and is asked on each connect.
    #[serde(default = "save_password_default", skip_serializing_if = "is_true")]
    pub save_password: bool,
    /// SSH private key file (SFTP only).
    #[serde(default)]
    pub key_path: Option<String>,
    /// Folder opened after connecting (empty: the user's home folder on
    /// SFTP, the root on the others).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    /// Extra settings of the kind (S3 endpoint, region and URL style).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub options: String,
    /// The keyring could not be read when the settings were loaded, so an
    /// empty `password` means "unknown", not "none": saving must keep the
    /// keyring entry instead of deleting it.
    #[serde(skip)]
    pub secret_unread: bool,
}

impl Default for Connection {
    fn default() -> Self {
        Self {
            name: String::new(),
            id: String::new(),
            kind: RemoteKind::default(),
            host: String::new(),
            port: String::new(),
            username: String::new(),
            password: None,
            save_password: true,
            key_path: None,
            path: String::new(),
            options: String::new(),
            secret_unread: false,
        }
    }
}

/// Connections save their password unless told otherwise (as releases
/// before the choice did).
fn save_password_default() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

/// Never prints the password (settings are `Debug`; a log line or panic
/// message with them must not leak it).
impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connection")
            .field("name", &self.name)
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("save_password", &self.save_password)
            .field("key_path", &self.key_path)
            .field("path", &self.path)
            .field("options", &self.options)
            .field("secret_unread", &self.secret_unread)
            .finish()
    }
}

impl Connection {
    /// The password (or S3 secret key), if known.
    pub fn secret(&self) -> Option<&str> {
        self.password.as_ref().map(|s| s.as_str())
    }

    /// Gives the connection an id when it has none.
    pub fn ensure_id(&mut self) {
        if self.id.is_empty() {
            self.id = uuid::Uuid::new_v4().simple().to_string();
        }
    }

    /// The port to connect to: the typed one, else the kind's default.
    pub fn port_number(&self) -> Option<u16> {
        self.port
            .trim()
            .parse()
            .ok()
            .or_else(|| self.kind.default_port())
    }

    /// `true` when the options turn certificate checks off (FTPS and
    /// WebDAV over HTTPS: `insecure=true`).
    pub fn insecure_tls(&self) -> bool {
        matches!(self.kind, RemoteKind::Ftps | RemoteKind::WebDavs)
            && self
                .options
                .trim_start_matches('?')
                .split('&')
                .any(|pair| matches!(pair, "insecure=true" | "insecure=1" | "insecure=yes"))
    }

    /// `true` when this connection reaches the server `kind://user@host:port`.
    pub fn matches(&self, kind: RemoteKind, host: &str, port: Option<u16>, user: &str) -> bool {
        self.kind == kind
            && self.host == host
            && self.username == user
            && self.port_number() == port
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_hides_the_password() {
        let conn = Connection {
            name: "box".into(),
            password: Some(crate::credential_prompt::Secret::new("hunter2".into())),
            ..Connection::default()
        };
        let text = format!("{conn:?}");
        assert!(!text.contains("hunter2"), "{text}");
        assert!(text.contains("box") && text.contains("redacted"), "{text}");
    }

    /// Connections of older files save their password, as before; only the
    /// choice not to is written.
    #[test]
    fn saving_the_password_is_the_default_and_only_off_is_written() {
        let old: Connection = toml::from_str("name = \"a\"\nhost = \"h\"").unwrap();
        assert!(old.save_password);
        assert!(Connection::default().save_password);
        assert!(!toml::to_string(&old).unwrap().contains("save_password"));
        let off = Connection {
            save_password: false,
            ..old
        };
        let text = toml::to_string(&off).unwrap();
        assert!(text.contains("save_password = false"), "{text}");
        assert!(!toml::from_str::<Connection>(&text).unwrap().save_password);
    }
}

//! The connection manager dialog: saved connections of every kind (SFTP,
//! FTP, FTPS, WebDAV, S3) on the left, the fields of the selected one on
//! the right, and Connect / Save / Delete / Cancel below.

use crate::app::state::types::ActivePanel;
use crate::app::text_input::TextField;
use crate::config::settings::{Connection, RemoteKind};

/// Rows of the form, in display order. `Kind` is a selector and
/// `SaveSecret` a checkbox; the others are text fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionField {
    Name,
    Kind,
    Host,
    Port,
    User,
    Password,
    SaveSecret,
    KeyPath,
    Folder,
    Options,
}

/// Number of text fields (every row but `Kind` and `SaveSecret`).
const TEXT_FIELDS: usize = 8;

impl ConnectionField {
    pub const ALL: [Self; 10] = [
        Self::Name,
        Self::Kind,
        Self::Host,
        Self::Port,
        Self::User,
        Self::Password,
        Self::SaveSecret,
        Self::KeyPath,
        Self::Folder,
        Self::Options,
    ];

    /// Label translation key; S3 names its host, user and password fields
    /// after what they hold, and the password of an SFTP connection with a
    /// key file is the key's passphrase.
    pub fn label_key(self, kind: RemoteKind, with_key: bool) -> &'static str {
        let s3 = kind == RemoteKind::S3;
        match self {
            Self::Name => "prompt_conn_name",
            Self::Kind => "prompt_conn_kind",
            Self::Host if s3 => "prompt_conn_bucket",
            Self::Host => "prompt_ssh_host",
            Self::Port => "prompt_ssh_port",
            Self::User if s3 => "prompt_conn_access_key",
            Self::User => "prompt_ssh_user",
            Self::Password if s3 => "prompt_conn_secret_key",
            Self::Password if with_key && kind == RemoteKind::Sftp => "prompt_conn_passphrase",
            Self::Password => "prompt_ssh_pass",
            Self::SaveSecret if s3 => "prompt_conn_save_secret_key",
            Self::SaveSecret => "prompt_conn_save_secret",
            Self::KeyPath => "prompt_ssh_key_path",
            Self::Folder => "prompt_conn_folder",
            Self::Options if s3 => "prompt_conn_options",
            Self::Options if matches!(kind, RemoteKind::Ftps | RemoteKind::WebDavs) => {
                "prompt_conn_tls_options"
            }
            Self::Options => "prompt_conn_other_options",
        }
    }

    /// Whether connections of `kind` use the field: only SFTP has a key
    /// file, and S3 has no port (its endpoint option says where).
    pub fn used_by(self, kind: RemoteKind) -> bool {
        match self {
            Self::KeyPath => kind == RemoteKind::Sftp,
            Self::Port => kind != RemoteKind::S3,
            _ => true,
        }
    }

    /// Dialog row of the field (row 0 is the connection list).
    pub fn row(self) -> usize {
        self as usize + 1
    }

    /// Index of the field in [`ConnectionPromptState::fields`] (`None`:
    /// the kind selector and the checkbox).
    fn text_index(self) -> Option<usize> {
        Some(match self {
            Self::Name => 0,
            Self::Host => 1,
            Self::Port => 2,
            Self::User => 3,
            Self::Password => 4,
            Self::KeyPath => 5,
            Self::Folder => 6,
            Self::Options => 7,
            Self::Kind | Self::SaveSecret => return None,
        })
    }
}

/// Connection dialog: list, kind selector, eight fields, the "save the
/// password" checkbox and five buttons.
#[derive(Debug, Clone)]
pub struct ConnectionPromptState {
    pub panel: ActivePanel,
    pub fields: [TextField; TEXT_FIELDS],
    pub kind: RemoteKind,
    /// Save the password (or passphrase, or S3 secret key) with the
    /// connection; off: it is asked on each connect.
    pub save_secret: bool,
    pub cursor_idx: usize,
    pub selected_idx: Option<usize>,
    /// The shown connection's password could not be read from the keyring:
    /// an empty password field means "keep it", not "none".
    secret_unread: bool,
}

impl ConnectionPromptState {
    pub const ROW_LIST: usize = 0;
    pub const LAST_FIELD: usize = ConnectionField::ALL.len();
    pub const BUTTON_CONNECT: usize = Self::LAST_FIELD + 1;
    pub const BUTTON_SAVE: usize = Self::LAST_FIELD + 2;
    /// Saves the fields as a new connection, leaving the shown one.
    pub const BUTTON_SAVE_AS: usize = Self::LAST_FIELD + 3;
    pub const BUTTON_DELETE: usize = Self::LAST_FIELD + 4;
    pub const BUTTON_CANCEL: usize = Self::LAST_FIELD + 5;
    pub const ROW_COUNT: usize = Self::LAST_FIELD + 6;

    /// Dialog for `panel`, showing the first connection when there is one.
    pub fn new(panel: ActivePanel, saved: &[Connection]) -> Self {
        let mut prompt = Self {
            panel,
            fields: Default::default(),
            kind: RemoteKind::default(),
            save_secret: true,
            cursor_idx: ConnectionField::Name.row(),
            selected_idx: None,
            secret_unread: false,
        };
        prompt.clear_fields();
        if let Some(first) = saved.first() {
            prompt.load(0, first);
            prompt.cursor_idx = Self::ROW_LIST;
        }
        prompt
    }

    /// The text field of `field` (`None`: the kind selector).
    pub fn text_field(&self, field: ConnectionField) -> Option<&TextField> {
        field.text_index().map(|idx| &self.fields[idx])
    }

    /// The text of `field` (empty for the kind selector).
    pub fn field(&self, field: ConnectionField) -> &str {
        self.text_field(field).map_or("", TextField::text)
    }

    /// Whether dialog row `row` is shown: the list, the buttons and the
    /// fields the protocol uses.
    pub fn row_shown(&self, row: usize) -> bool {
        match row.checked_sub(1).and_then(|i| ConnectionField::ALL.get(i)) {
            Some(field) => field.used_by(self.kind),
            None => row < Self::ROW_COUNT,
        }
    }

    /// The shown rows, in order (the list, fields, buttons).
    pub fn shown_rows(&self) -> Vec<usize> {
        (0..Self::ROW_COUNT)
            .filter(|&r| self.row_shown(r))
            .collect()
    }

    /// The shown fields, in order.
    pub fn shown_fields(&self) -> impl Iterator<Item = ConnectionField> + '_ {
        ConnectionField::ALL
            .into_iter()
            .filter(|f| f.used_by(self.kind))
    }

    /// The shown row after (`forward`) or before row `row`, wrapping.
    pub fn step_row(&self, row: usize, forward: bool) -> usize {
        let rows = self.shown_rows();
        let at = rows.iter().position(|&r| r >= row).unwrap_or(0);
        let at = match (forward, rows.get(at) == Some(&row)) {
            (true, true) => at + 1,
            (true, false) => at,
            (false, _) => at + rows.len() - 1,
        };
        rows[at % rows.len()]
    }

    /// Whether the password field holds a key passphrase (SFTP with a key
    /// file).
    pub fn with_key(&self) -> bool {
        self.kind == RemoteKind::Sftp && !self.field(ConnectionField::KeyPath).trim().is_empty()
    }

    /// The field on dialog row `row`: `Some((field, None))` for the kind
    /// selector and the checkbox, `Some((field, Some(text)))` for a text
    /// field.
    pub fn field_at(&mut self, row: usize) -> Option<(ConnectionField, Option<&mut TextField>)> {
        let field = *ConnectionField::ALL.get(row.checked_sub(1)?)?;
        Some((field, field.text_index().map(|idx| &mut self.fields[idx])))
    }

    /// The text field on dialog row `row`, if that row is one.
    pub fn text_field_at(&mut self, row: usize) -> Option<&mut TextField> {
        self.field_at(row).and_then(|(_, text)| text)
    }

    fn set(&mut self, field: ConnectionField, value: impl Into<String>) {
        if let Some(idx) = field.text_index() {
            self.fields[idx].set_text(value);
        }
    }

    /// Shows connection `idx` in the fields.
    pub fn load(&mut self, idx: usize, c: &Connection) {
        use ConnectionField as F;
        self.selected_idx = Some(idx);
        self.kind = c.kind;
        self.save_secret = c.save_password;
        self.secret_unread = c.secret_unread;
        self.set(F::Name, c.name.clone());
        self.set(F::Host, c.host.clone());
        self.set(F::Port, c.port.clone());
        self.set(F::User, c.username.clone());
        self.set(F::Password, c.secret().unwrap_or_default());
        self.set(F::KeyPath, c.key_path.clone().unwrap_or_default());
        self.set(F::Folder, c.path.clone());
        self.set(F::Options, c.options.clone());
    }

    /// Empty fields for a new SFTP connection on the default port.
    pub fn clear_fields(&mut self) {
        self.selected_idx = None;
        self.secret_unread = false;
        self.kind = RemoteKind::default();
        self.save_secret = true;
        for field in &mut self.fields {
            field.clear();
        }
        self.set_default_port();
    }

    fn set_default_port(&mut self) {
        let port = self.kind.default_port().map(|p| p.to_string());
        self.set(ConnectionField::Port, port.unwrap_or_default());
    }

    /// Switches to the next (`forward`) or previous kind. A port that was
    /// the old kind's default follows to the new kind's.
    pub fn cycle_kind(&mut self, forward: bool) {
        let typed = self.field(ConnectionField::Port).trim().to_string();
        let was_default =
            typed.is_empty() || self.kind.default_port().map(|p| p.to_string()) == Some(typed);
        self.kind = self.kind.cycle(forward);
        if was_default {
            self.set_default_port();
        }
    }

    /// The fields as a connection (trimmed; empty password / key mean
    /// none; fields the protocol does not use are left out).
    pub fn to_connection(&self) -> Connection {
        use ConnectionField as F;
        let optional = |f: F| {
            Some(self.field(f).to_string()).filter(|s| !s.is_empty() && f.used_by(self.kind))
        };
        let trimmed = |f: F| self.field(f).trim().to_string();
        let password = optional(F::Password).map(crate::credential_prompt::Secret::new);
        Connection {
            name: trimmed(F::Name),
            // Kept from the saved connection it replaces (see `save`).
            id: String::new(),
            kind: self.kind,
            host: trimmed(F::Host),
            port: trimmed(F::Port),
            username: trimmed(F::User),
            secret_unread: self.secret_unread && password.is_none(),
            password,
            save_password: self.save_secret,
            key_path: optional(F::KeyPath),
            path: trimmed(F::Folder),
            options: trimmed(F::Options),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connection(name: &str) -> Connection {
        Connection {
            name: name.into(),
            host: "h".into(),
            port: "2222".into(),
            username: "u".into(),
            key_path: Some("k".into()),
            ..Connection::default()
        }
    }

    #[test]
    fn opens_on_first_connection_or_empty_form() {
        let empty = ConnectionPromptState::new(ActivePanel::Left, &[]);
        assert_eq!(empty.cursor_idx, ConnectionField::Name.row());
        assert_eq!(empty.field(ConnectionField::Port), "22");
        let p = ConnectionPromptState::new(ActivePanel::Left, &[connection("a")]);
        assert_eq!(p.cursor_idx, ConnectionPromptState::ROW_LIST);
        assert_eq!(p.field(ConnectionField::Port), "2222");
        assert_eq!(p.to_connection(), connection("a"));
    }

    #[test]
    fn field_rows_map_to_fields() {
        let mut p = ConnectionPromptState::new(ActivePanel::Right, &[]);
        assert!(p.field_at(0).is_none());
        assert!(p.field_at(ConnectionPromptState::BUTTON_CONNECT).is_none());
        let (field, text) = p.field_at(ConnectionField::Kind.row()).unwrap();
        assert_eq!((field, text.is_none()), (ConnectionField::Kind, true));
        let text = p.text_field_at(ConnectionField::Options.row()).unwrap();
        text.insert_char('x');
        assert_eq!(p.to_connection().options, "x");
        p.text_field_at(ConnectionField::User.row())
            .unwrap()
            .insert_char('y');
        assert_eq!(p.to_connection().username, "y");
    }

    #[test]
    fn changing_the_kind_moves_a_default_port_only() {
        let mut p = ConnectionPromptState::new(ActivePanel::Left, &[]);
        p.cycle_kind(true);
        assert_eq!(p.kind, RemoteKind::Ftp);
        assert_eq!(p.field(ConnectionField::Port), "21");
        p.cycle_kind(false);
        p.cycle_kind(false);
        assert_eq!(p.kind, RemoteKind::S3);
        assert_eq!(p.field(ConnectionField::Port), "");
        let mut typed = ConnectionPromptState::new(ActivePanel::Left, &[connection("a")]);
        typed.cycle_kind(true);
        assert_eq!(
            typed.field(ConnectionField::Port),
            "2222",
            "typed port kept"
        );
    }

    /// Only SFTP shows Key Path and S3 has no Port; the keys skip the rows
    /// a protocol does not show.
    #[test]
    fn rows_a_protocol_does_not_use_are_hidden_and_skipped() {
        use ConnectionField as F;
        let mut p = ConnectionPromptState::new(ActivePanel::Left, &[]);
        assert!(p.row_shown(F::KeyPath.row()));
        assert_eq!(p.step_row(F::SaveSecret.row(), true), F::KeyPath.row());
        p.cycle_kind(true);
        assert_eq!(p.kind, RemoteKind::Ftp);
        assert!(!p.row_shown(F::KeyPath.row()));
        assert_eq!(p.step_row(F::SaveSecret.row(), true), F::Folder.row());
        assert_eq!(p.step_row(F::Folder.row(), false), F::SaveSecret.row());
        // Wrapping: from Cancel to the list and back.
        let cancel = ConnectionPromptState::BUTTON_CANCEL;
        assert_eq!(p.step_row(cancel, true), ConnectionPromptState::ROW_LIST);
        assert_eq!(p.step_row(ConnectionPromptState::ROW_LIST, false), cancel);
        p.kind = RemoteKind::S3;
        assert!(!p.row_shown(F::Port.row()));
        assert_eq!(p.step_row(F::Host.row(), true), F::User.row());
        // A key path typed for SFTP is not kept for another protocol.
        p.kind = RemoteKind::Sftp;
        p.text_field_at(F::KeyPath.row())
            .unwrap()
            .set_text("~/.ssh/id");
        assert!(p.with_key());
        assert_eq!(
            F::Password.label_key(p.kind, true),
            "prompt_conn_passphrase"
        );
        p.kind = RemoteKind::WebDav;
        assert_eq!(p.to_connection().key_path, None);
    }

    #[test]
    fn the_save_choice_is_loaded_and_saved() {
        let mut no_save = connection("a");
        no_save.save_password = false;
        let mut p = ConnectionPromptState::new(ActivePanel::Left, &[no_save]);
        assert!(!p.save_secret);
        assert!(!p.to_connection().save_password);
        p.clear_fields();
        assert!(p.save_secret, "new connections save it, as before");
    }

    #[test]
    fn an_unread_password_stays_unknown_until_one_is_typed() {
        let mut saved = connection("a");
        saved.secret_unread = true;
        let mut p = ConnectionPromptState::new(ActivePanel::Left, &[saved]);
        assert!(p.to_connection().secret_unread);
        p.text_field_at(ConnectionField::Password.row())
            .unwrap()
            .insert_char('p');
        let typed = p.to_connection();
        assert!(!typed.secret_unread);
        assert_eq!(typed.secret(), Some("p"));
    }
}

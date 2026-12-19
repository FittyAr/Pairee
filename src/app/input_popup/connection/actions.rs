//! Enter in the connection dialog: connect (to the saved connection under
//! the cursor, too), save (or save as a new one) / delete one, or cancel.

use crate::app::context::AppContext;
use crate::app::state::popup::ConnectionField;
use crate::app::state::{AppState, ConnectionPromptState as Prompt, PopupType, TabId};
use crate::config::localization::t;
use crate::config::settings::{Connection, RemoteKind};

pub fn handle_enter(state: &mut AppState, context: &mut AppContext) {
    let Some(PopupType::ConnectionPrompt(prompt)) = state.dialogs.top_mut() else {
        return;
    };
    match prompt.cursor_idx {
        Prompt::ROW_LIST => {
            let saved = &context.config.settings.connections;
            let idx = prompt.selected_idx.unwrap_or(0);
            // Enter on a saved connection connects to it at once.
            if let Some(conn) = saved.get(idx) {
                prompt.load(idx, conn);
            }
            connect(state, context);
        }
        Prompt::BUTTON_CANCEL => state.dialogs.clear(),
        Prompt::BUTTON_SAVE => {
            if let Err(key) = save(prompt, context) {
                state.dialogs.push(PopupType::error(t(key)));
            }
        }
        Prompt::BUTTON_SAVE_AS => {
            if let Err(message) = save_as(prompt, context) {
                state.dialogs.push(PopupType::error(message));
            }
        }
        Prompt::BUTTON_DELETE => delete(prompt, context),
        _ => connect(state, context),
    }
}

/// The message key of the first required field `conn` is missing, if any
/// (`saving`: the name is required too).
fn missing_field(conn: &Connection, saving: bool) -> Option<&'static str> {
    if saving && conn.name.is_empty() {
        return Some("error_ssh_preset_name_empty");
    }
    if conn.host.is_empty() {
        return Some(if conn.kind == RemoteKind::S3 {
            "error_conn_bucket_empty"
        } else {
            "error_ssh_host_empty"
        });
    }
    // FTP and WebDAV may log in anonymously, S3 with the environment's keys.
    if conn.kind == RemoteKind::Sftp && conn.username.is_empty() {
        return Some("error_ssh_user_empty");
    }
    None
}

/// Saves the fields as a connection: over the one the dialog shows (so a
/// rename keeps it a single entry), else over one with the same name, else
/// as a new one. `Err` holds the message key of a missing required field.
fn save(prompt: &mut Prompt, context: &mut AppContext) -> Result<(), &'static str> {
    let mut conn = to_save(prompt);
    if let Some(key) = missing_field(&conn, true) {
        return Err(key);
    }
    let saved = &mut context.config.settings.connections;
    let shown = prompt.selected_idx.filter(|&i| {
        // Renaming onto another saved connection would make two of one name.
        i < saved.len()
            && !saved
                .iter()
                .enumerate()
                .any(|(j, c)| j != i && c.name == conn.name)
    });
    let idx = match shown.or_else(|| saved.iter().position(|c| c.name == conn.name)) {
        Some(idx) => {
            // The same connection: its keyring entry stays its own.
            conn.id = std::mem::take(&mut saved[idx].id);
            conn.ensure_id();
            saved[idx] = conn;
            idx
        }
        None => {
            conn.ensure_id();
            saved.push(conn);
            saved.len() - 1
        }
    };
    prompt.selected_idx = Some(idx);
    context.config.save_logging();
    Ok(())
}

/// The fields as a connection to save: one that does not save its password
/// keeps none, also for the rest of this session (it is asked on each
/// connect; the dialog's own Connect still uses what was typed).
fn to_save(prompt: &Prompt) -> Connection {
    let mut conn = prompt.to_connection();
    if !conn.save_password {
        conn.password = None;
        conn.secret_unread = false;
    }
    conn
}

/// Saves the fields as a new connection (with an id and keyring entry of
/// its own), leaving the shown one as it was. The name must be new; `Err`
/// holds the message to show.
fn save_as(prompt: &mut Prompt, context: &mut AppContext) -> Result<(), String> {
    let mut conn = to_save(prompt);
    if let Some(key) = missing_field(&conn, true) {
        return Err(t(key));
    }
    let saved = &mut context.config.settings.connections;
    if saved.iter().any(|c| c.name == conn.name) {
        return Err(t("error_conn_name_taken").replacen("{}", &conn.name, 1));
    }
    // A copy of a connection whose password could not be read has none.
    conn.secret_unread = false;
    conn.ensure_id();
    saved.push(conn);
    let idx = saved.len() - 1;
    prompt.load(idx, &saved[idx]);
    context.config.save_logging();
    Ok(())
}

/// Deletes the selected connection and shows the next one (or empty fields).
fn delete(prompt: &mut Prompt, context: &mut AppContext) {
    let Some(idx) = prompt.selected_idx else {
        return;
    };
    let saved = &mut context.config.settings.connections;
    if idx >= saved.len() {
        return;
    }
    saved.remove(idx);
    match saved.len() {
        0 => {
            prompt.clear_fields();
            prompt.cursor_idx = ConnectionField::Name.row();
        }
        len => {
            let next = idx.min(len - 1);
            prompt.load(next, &saved[next]);
            prompt.cursor_idx = Prompt::ROW_LIST;
        }
    }
    context.config.save_logging();
}

/// Validates the fields and connects in the background.
fn connect(state: &mut AppState, context: &AppContext) {
    let Some(PopupType::ConnectionPrompt(prompt)) = state.dialogs.top() else {
        return;
    };
    let conn = prompt.to_connection();
    let panel = state.panels.active_tab_id(prompt.panel);
    // Messages open over the dialog: closing them returns to the fields.
    if let Some(key) = missing_field(&conn, false) {
        state.dialogs.push(PopupType::error(t(key)));
        return;
    }
    let message = t("progress_connecting_remote").replacen(
        "{}",
        &crate::fs::remote::user_at_host(&conn.username, &conn.host),
        1,
    );
    state.dialogs.push(PopupType::info(message));
    start_connection(state, context, panel, conn);
}

/// Connects tab `panel` with `conn` in the background (blocking login on
/// the job pool, where a missing password may be asked for), applied by
/// `process_remote_connect_updates` on the UI thread.
pub fn start_connection(
    state: &mut AppState,
    context: &AppContext,
    panel: TabId,
    mut conn: Connection,
) {
    if conn.insecure_tls() {
        state.dialogs.push(PopupType::info(
            t("remote_tls_insecure_warning").replacen("{}", &conn.name, 1),
        ));
    }
    // Starting replaces a running connection: a restored tab waiting for
    // it tries again later instead of waiting forever.
    if state.remote_connect.is_running() {
        crate::app::session::remote::requeue_pending(state);
    }
    let timeout = std::time::Duration::from_secs(context.config.settings.ssh_timeout_secs);
    let asker = state.credential_requests.asker();
    state.remote_connect.start(move |_| {
        crate::config::credentials::retry_unread(&mut conn);
        let ask = |request| asker.ask(request);
        (panel, crate::fs::remote::open(&conn, timeout, &ask))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::ActivePanel;
    use crate::app::state::popup::ConnectionField;
    use crate::config::AppConfig;

    fn connection(name: &str, host: &str) -> Connection {
        let mut conn = Connection {
            name: name.into(),
            host: host.into(),
            username: "me".into(),
            ..Connection::default()
        };
        conn.ensure_id();
        conn
    }

    fn type_into(prompt: &mut Prompt, field: ConnectionField, text: &str) {
        prompt.text_field_at(field.row()).unwrap().set_text(text);
    }

    #[test]
    fn renaming_the_shown_connection_keeps_one_entry_and_its_id() {
        let mut context = AppContext::new(AppConfig::default());
        let first = connection("one", "a");
        let id = first.id.clone();
        context.config.settings.connections = vec![first, connection("two", "b")];
        let mut prompt = Prompt::new(ActivePanel::Left, &context.config.settings.connections);
        type_into(&mut prompt, ConnectionField::Name, "uno");
        save(&mut prompt, &mut context).unwrap();
        let saved = &context.config.settings.connections;
        assert_eq!(saved.len(), 2, "no duplicate");
        assert_eq!(
            (saved[0].name.as_str(), saved[0].id.as_str()),
            ("uno", id.as_str())
        );
        assert_eq!(prompt.selected_idx, Some(0));
    }

    #[test]
    fn enter_on_a_saved_connection_connects_to_it() {
        let mut context = AppContext::new(AppConfig::default());
        // No user: connecting stops at the check, before any network.
        let mut saved = connection("box", "host");
        saved.username.clear();
        context.config.settings.connections = vec![saved];
        let mut state = AppState::new(".".into(), ".".into());
        let prompt = Prompt::new(ActivePanel::Left, &context.config.settings.connections);
        state
            .dialogs
            .replace(PopupType::ConnectionPrompt(Box::new(prompt)));
        let Some(PopupType::ConnectionPrompt(prompt)) = state.dialogs.top_mut() else {
            unreachable!()
        };
        prompt.cursor_idx = Prompt::ROW_LIST;
        handle_enter(&mut state, &mut context);
        assert!(
            matches!(state.dialogs.top(), Some(PopupType::Error(_))),
            "it tried to connect (and said what is missing)"
        );
        state.dialogs.pop();
        assert!(matches!(
            state.dialogs.top(),
            Some(PopupType::ConnectionPrompt(_))
        ));
    }

    /// Save as copies the fields under the new name; the shown connection
    /// (its id and keyring entry) stays as it was.
    #[test]
    fn save_as_adds_a_copy_and_keeps_the_original() {
        let mut context = AppContext::new(AppConfig::default());
        let first = connection("one", "a");
        let id = first.id.clone();
        context.config.settings.connections = vec![first];
        let mut prompt = Prompt::new(ActivePanel::Left, &context.config.settings.connections);
        type_into(&mut prompt, ConnectionField::Name, "two");
        type_into(&mut prompt, ConnectionField::Host, "b");
        save_as(&mut prompt, &mut context).unwrap();
        let saved = &context.config.settings.connections;
        assert_eq!(saved.len(), 2);
        assert_eq!(
            (saved[0].name.as_str(), saved[0].host.as_str()),
            ("one", "a")
        );
        assert_eq!(saved[0].id, id);
        assert_eq!(
            (saved[1].name.as_str(), saved[1].host.as_str()),
            ("two", "b")
        );
        assert!(!saved[1].id.is_empty() && saved[1].id != id);
        assert_eq!(prompt.selected_idx, Some(1), "the copy is shown");

        // A name that is taken is refused, nothing changes.
        type_into(&mut prompt, ConnectionField::Name, "one");
        let err = save_as(&mut prompt, &mut context).unwrap_err();
        assert!(err.contains("one"), "{err}");
        assert_eq!(context.config.settings.connections.len(), 2);
    }

    #[test]
    fn a_connection_that_does_not_save_its_password_forgets_it() {
        let mut context = AppContext::new(AppConfig::default());
        let mut prompt = Prompt::new(ActivePanel::Left, &[]);
        type_into(&mut prompt, ConnectionField::Name, "box");
        type_into(&mut prompt, ConnectionField::Host, "h");
        type_into(&mut prompt, ConnectionField::User, "u");
        type_into(&mut prompt, ConnectionField::Password, "pw");
        prompt.save_secret = false;
        save(&mut prompt, &mut context).unwrap();
        let conn = &context.config.settings.connections[0];
        assert!(!conn.save_password && conn.password.is_none());
        // Connecting from the dialog still uses what was typed.
        assert_eq!(prompt.to_connection().secret(), Some("pw"));
    }

    #[test]
    fn a_new_name_in_an_empty_dialog_adds_a_connection() {
        let mut context = AppContext::new(AppConfig::default());
        let mut prompt = Prompt::new(ActivePanel::Left, &[]);
        type_into(&mut prompt, ConnectionField::Name, "new");
        type_into(&mut prompt, ConnectionField::Host, "h");
        type_into(&mut prompt, ConnectionField::User, "u");
        save(&mut prompt, &mut context).unwrap();
        assert_eq!(context.config.settings.connections.len(), 1);
    }
}

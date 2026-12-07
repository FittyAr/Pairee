//! The connection manager (FEAT-11) and credential prompts: saving
//! connections of any kind, connecting panels to the in-process FTP and
//! WebDAV test servers and copying local ↔ remote and remote ↔ remote
//! through the transfer engine; a background job asking for a password.

use crate::app::state::PopupType;
use crate::app::state::popup::{ConnectionPromptState, CredentialPrompt};
use crate::config::localization::t;
use crate::config::settings::{Connection, RemoteKind};
use crate::credential_prompt::CredentialRequest;
use crate::fs::remote::tests::served_folder;
use crate::test_harness::Harness;

/// Tab presses from dialog row `from` to row `to` for a connection of
/// `kind` (Tab skips the fields the protocol does not use).
fn tabs(kind: RemoteKind, from: usize, to: usize) -> usize {
    let mut prompt = ConnectionPromptState::new(crate::app::state::ActivePanel::Left, &[]);
    prompt.kind = kind;
    let rows = prompt.shown_rows();
    let at = |row| rows.iter().position(|&r| r == row).unwrap();
    at(to) - at(from)
}

/// Tab presses from the connection list to the Connect button (FTP and
/// WebDAV connections: no Key Path row).
fn to_connect() -> usize {
    tabs(
        RemoteKind::Ftp,
        ConnectionPromptState::ROW_LIST,
        ConnectionPromptState::BUTTON_CONNECT,
    )
}

fn saved(name: &str, kind: RemoteKind, addr: std::net::SocketAddr, folder: &str) -> Connection {
    Connection {
        name: name.into(),
        kind,
        host: addr.ip().to_string(),
        port: addr.port().to_string(),
        path: format!("/{folder}"),
        ..Connection::default()
    }
}

#[test]
fn new_connections_of_any_kind_are_saved_from_the_dialog() {
    let mut h = Harness::new();
    h.keys("@ssh_connect");
    assert!(matches!(
        h.state.dialogs.top(),
        Some(PopupType::ConnectionPrompt(_))
    ));
    // Name, then the protocol (two steps right: FTP, FTPS), then the host.
    h.text("files")
        .keys("Down Right Right Down")
        .text("ftp.example.org");
    let host = crate::app::state::popup::ConnectionField::Host.row();
    let to_save = tabs(RemoteKind::Ftps, host, ConnectionPromptState::BUTTON_SAVE);
    h.keys(&format!("Tab*{to_save}")).keys("Enter");
    let conn = &h.ctx.config.settings.connections[0];
    assert_eq!(
        (
            conn.name.as_str(),
            conn.kind,
            conn.host.as_str(),
            conn.port.as_str()
        ),
        ("files", RemoteKind::Ftps, "ftp.example.org", "21")
    );
    h.render();
    h.assert_screen("files (FTPS)");
}

/// The dialog shows only what the protocol uses, moves a default port
/// along with the protocol (a typed one stays), says where the password
/// would be saved and lets the user not save it.
#[test]
fn the_dialog_follows_the_protocol_and_says_where_the_password_goes() {
    use crate::app::state::popup::ConnectionField as F;
    fn prompt(h: &Harness) -> &ConnectionPromptState {
        match h.state.dialogs.top() {
            Some(PopupType::ConnectionPrompt(prompt)) => prompt,
            other => panic!("not the connection dialog: {other:?}"),
        }
    }
    let key_path = t("prompt_ssh_key_path").trim().to_string();
    let mut h = Harness::new();
    h.keys("@ssh_connect").render();
    assert_eq!(prompt(&h).field(F::Port), "22");
    h.assert_screen(&key_path);
    let keyring = t("conn_secret_in_keyring").replacen(
        "{}",
        &t(crate::config::credentials::keyring_name_key()),
        1,
    );
    h.assert_screen(&format!("[x] {keyring}"));

    // From Name to the protocol: FTP, FTPS, WebDAV, WebDAV (HTTPS).
    h.keys("Down");
    for (kind, port) in [
        (RemoteKind::Ftp, "21"),
        (RemoteKind::Ftps, "21"),
        (RemoteKind::WebDav, "80"),
        (RemoteKind::WebDavs, "443"),
    ] {
        h.keys("Right").render();
        assert_eq!((prompt(&h).kind, prompt(&h).field(F::Port)), (kind, port));
        h.assert_no_screen(&key_path);
    }
    // A port the user typed is kept.
    h.keys("Down Down Ctrl+U").text("8080").keys("Up Up Left");
    assert_eq!(prompt(&h).kind, RemoteKind::WebDav);
    assert_eq!(prompt(&h).field(F::Port), "8080");

    // The checkbox: Space turns saving the password off.
    let to_checkbox = tabs(RemoteKind::WebDav, F::Kind.row(), F::SaveSecret.row());
    h.keys(&format!("Tab*{to_checkbox} Space")).render();
    assert!(!prompt(&h).save_secret);
    h.assert_screen(&format!("[ ] {}", t("conn_secret_not_saved")));
}

#[test]
fn panels_connect_and_copy_between_local_and_remote_folders() {
    let (ftp_dir, ftp_addr, ftp_folder, _ftp_turn) = served_folder(false);
    let (dav_dir, dav_addr, dav_folder, _) = served_folder(true);
    let mut h = Harness::builder()
        .settings(|s| {
            s.connections = vec![
                saved("ftp", RemoteKind::Ftp, ftp_addr, &ftp_folder),
                saved("dav", RemoteKind::WebDav, dav_addr, &dav_folder),
            ];
        })
        .build();
    let remote = |h: &Harness, right: bool| {
        let side = if right {
            crate::app::state::ActivePanel::Right
        } else {
            crate::app::state::ActivePanel::Left
        };
        h.state.panels.side(side).source.remote().is_some()
    };

    // Left panel: the FTP connection (first in the list).
    h.keys(&format!("@ssh_connect Tab*{} Enter", to_connect()));
    h.wait_until("FTP panel", |h| remote(h, false));
    h.settle();
    h.render();
    h.assert_screen("[FTP: ");

    // Upload: local (right) → FTP (left).
    h.write("work/right/up.txt", "uploaded");
    h.keys("Tab").reread().focus("up.txt").keys("@copy Enter");
    h.wait_until("upload", |_| ftp_dir.path().join("up.txt").exists());
    h.settle();
    assert_eq!(
        std::fs::read(ftp_dir.path().join("up.txt")).unwrap(),
        b"uploaded"
    );

    // Download: FTP (left) → local (right).
    std::fs::write(ftp_dir.path().join("down.txt"), "downloaded").unwrap();
    h.keys("Tab").reread().focus("down.txt").keys("@copy Enter");
    h.wait_until("download", |h| h.exists("work/right/down.txt"));
    h.settle();
    assert_eq!(h.read("work/right/down.txt"), b"downloaded");

    // Right panel: the WebDAV connection; then FTP → WebDAV.
    h.keys(&format!("Tab @ssh_connect Down Tab*{} Enter", to_connect()));
    h.wait_until("WebDAV panel", |h| remote(h, true));
    h.settle();
    h.keys("Tab").reread().focus("up.txt").keys("@copy Enter");
    h.wait_until("remote to remote", |_| {
        dav_dir.path().join("up.txt").exists()
    });
    h.settle();
    assert_eq!(
        std::fs::read(dav_dir.path().join("up.txt")).unwrap(),
        b"uploaded"
    );
}

/// Waits for the prompt of a request made on another thread.
fn wait_for_prompt(h: &mut Harness) {
    h.wait_until("credential prompt", |h| {
        h.state.dialogs.top_as::<CredentialPrompt>().is_some()
    });
}

#[test]
fn background_jobs_get_the_secret_typed_in_the_prompt() {
    let mut h = Harness::new();
    let asker = h.state.credential_requests.asker();
    let job = std::thread::spawn(move || asker.ask(CredentialRequest::password("me@host")));
    wait_for_prompt(&mut h);
    h.text("s3cret");
    h.render();
    h.assert_screen("me@host");
    h.assert_screen("******");
    h.assert_no_screen("s3cret");
    h.keys("Enter");
    assert_eq!(
        job.join().unwrap().as_deref().map(String::as_str),
        Some("s3cret")
    );
    assert!(h.state.dialogs.top_as::<CredentialPrompt>().is_none());
}

#[test]
fn escape_cancels_and_a_replaced_prompt_comes_back() {
    let mut h = Harness::new();
    let asker = h.state.credential_requests.asker();
    let ask = |asker: crate::credential_prompt::Asker| {
        std::thread::spawn(move || {
            asker.ask(CredentialRequest::passphrase(std::path::Path::new("id")))
        })
    };
    let job = ask(asker.clone());
    wait_for_prompt(&mut h);
    h.keys("Esc");
    assert_eq!(job.join().unwrap(), None);

    // Another dialog replaced the prompt: the request is not dropped
    // behind the user's back, the prompt comes back to be answered.
    let job = ask(asker);
    wait_for_prompt(&mut h);
    h.state.dialogs.clear();
    h.pump();
    wait_for_prompt(&mut h);
    h.keys("Esc");
    assert_eq!(job.join().unwrap(), None);
}

/// The unknown SSH host key question shows the server, the key type and
/// the fingerprint. Enter alone rejects (Reject is focused first); the
/// arrows pick "accept once" or "accept and save", and so does a click.
#[test]
fn an_unknown_host_key_is_shown_and_rejected_by_default() {
    use crate::credential_prompt::HostKeyAnswer;
    let mut h = Harness::new();
    let asker = h.state.credential_requests.asker();
    let ask = |asker: crate::credential_prompt::Asker| {
        std::thread::spawn(move || {
            asker
                .ask(CredentialRequest::host_key(
                    "srv.example:2222",
                    "ssh-ed25519",
                    "SHA256:HKpZ2uqs5STCJLwM6jW4TKd/7QKIv27KAUodHXHh5nU",
                ))
                .and_then(|a| HostKeyAnswer::parse(&a))
        })
    };
    let job = ask(asker.clone());
    wait_for_prompt(&mut h);
    h.render();
    h.assert_screen("srv.example:2222");
    h.assert_screen("ssh-ed25519");
    h.assert_screen("SHA256:HKpZ2uqs5STCJLwM6jW4TKd/7QKIv27KAUodHXHh5nU");
    // Typing does nothing; Enter presses the focused Reject.
    h.text("y");
    h.keys("Enter");
    assert_eq!(job.join().unwrap(), None);

    let job = ask(asker.clone());
    wait_for_prompt(&mut h);
    h.keys("Left Enter");
    assert_eq!(job.join().unwrap(), Some(HostKeyAnswer::Save));

    let job = ask(asker.clone());
    wait_for_prompt(&mut h);
    h.keys("Left Left Left Enter");
    assert_eq!(job.join().unwrap(), Some(HostKeyAnswer::Once));

    let job = ask(asker.clone());
    wait_for_prompt(&mut h);
    h.keys("Left Esc");
    assert_eq!(job.join().unwrap(), None);

    // A click presses its button.
    let job = ask(asker);
    wait_for_prompt(&mut h);
    let once = t("credential_prompt_host_key_once");
    let (column, row) = h.locate(&once);
    h.click(column + 2, row);
    assert_eq!(job.join().unwrap(), Some(HostKeyAnswer::Once));
    assert!(h.state.dialogs.top_as::<CredentialPrompt>().is_none());
}

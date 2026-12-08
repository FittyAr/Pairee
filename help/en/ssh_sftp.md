# Remote Connections Manual (SFTP, FTP, FTPS, WebDAV, S3)

Pairee can show a remote server in either panel and copy between any two places: local ↔ remote and remote ↔ remote (for example from an FTP server straight to an S3 bucket). The protocols are SFTP (SSH), FTP, FTPS (FTP with explicit TLS), WebDAV (HTTP or HTTPS) and S3 (Amazon S3 and compatible stores such as MinIO, Garage, Ceph or Cloudflare R2).

---

## 1. Opening the Connection Manager

1. **Shortcut Key:** Press **`Ctrl+Alt+R`** (also `<leader>ss` in the Neovim preset).
2. **Dropdown Menu:** **`Left`** (or **`Right`**) → **`Connect to server...`**.

The connection opens in the panel that was active.

---

## 2. The Connection Dialog

The left column lists the saved connections with their protocol, e.g. `backup (SFTP)`. Use the arrow keys (or click) to show one in the fields on the right. `Tab` / `Shift+Tab` walk through the list, the fields and the buttons. Only the fields the protocol uses are shown: **Key Path** for SFTP only, **Port** for every protocol but S3.

| Field | Meaning |
| :--- | :--- |
| **Name** | A label for the saved connection. |
| **Protocol** | SFTP (SSH: pick it to connect over SSH), FTP, FTPS, WebDAV, WebDAV (HTTPS) or S3. Change it with `←` / `→` or `Space`. A port that was the old protocol's default follows to the new one's. |
| **Host** (**Bucket** for S3) | The server name or IP address; for S3, the bucket. |
| **Port** | Empty uses the protocol's default (22, 21, 80 or 443). Not used by S3. |
| **User** (**Access key** for S3) | The login name. FTP and WebDAV log in anonymously without one; S3 then uses `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY`. |
| **Password** (**Secret key** for S3; **Passphrase** for SFTP with a Key Path) | Kept where **Save password** says (see §5). It may stay empty: Pairee asks for it when connecting. For SFTP with a key file it is the key's passphrase. |
| **Save password** | `[x]` (the default): the password is saved with the connection, and the row says where: `in Secret Service` (the system keyring; *macOS Keychain*, *Credential Manager* on Windows), `in config.toml (plain text)` when there is no keyring and you opted in, or `can't: no keyring found` (kept until Pairee closes). `[ ]` (`Space` toggles it): the password is not saved anywhere, a password saved before is removed from the keyring, and it is asked on each connect. |
| **Key Path** | SFTP only: your private key file. Empty: ssh-agent and the default keys in `~/.ssh` are tried. |
| **Folder** | The folder opened after connecting (empty: your home folder on an SFTP server, the root on the others). For WebDAV and S3 it is the root of the panel (an S3 key prefix). |
| **S3 options** | S3 only: `endpoint=https://minio.local:9000&region=eu-west-1&path_style=true`. Without an endpoint, AWS is used. |
| **TLS options** | FTPS and WebDAV (HTTPS): `ca=/path/to/cert.pem` trusts the certificates of that PEM file (a private CA, or the server's own self-signed certificate) besides the system's; `insecure=true` turns certificate checks off (Pairee warns every time it connects: anyone on the network path could read the password). Join several with `&`. |

### Certificates (FTPS, WebDAV over HTTPS)
Pairee checks the server's certificate against the system's trusted authorities, like a browser. When a server presents a certificate the system does not trust (self-signed, or from a private authority), Pairee shows its **SHA-256 fingerprint** and asks:
* **Enter** trusts it for that server (host and port) from now on: it is saved as `certs/<host>_<port>.pem` in the configuration folder (delete the file to forget it). Compare the fingerprint with the one the server's administrator gave you first.
* **Esc** refuses it and the connection fails.

For a private authority used by several servers, put its certificate in a PEM file and add `ca=<file>` to the TLS options instead.

### Host keys (SFTP)
Pairee checks the server's host key against `~/.ssh/known_hosts`, the file OpenSSH uses. When the server is not in that file yet (or the file does not exist), Pairee shows the server (host and port), the key type and its **SHA256 fingerprint** in the form `ssh` prints (`SHA256:...`), and asks:
* **Accept once** trusts the key for this connection only (its terminals and reconnections too); you are asked again next time.
* **Accept and save** adds the key to `~/.ssh/known_hosts` (`host` for port 22, `[host]:port` for others; the file and folder are created readable only by you), so it is trusted from now on, also by `ssh`.
* **Reject** (focused first, also `Esc`) refuses it and the connection fails.

Use `←` / `→` to pick and `Enter` to confirm. Compare the fingerprint with the one the server's administrator gave you first (on the server: `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub`).

A server whose key is in `known_hosts` but **different** is always refused, with a warning that names the new key's fingerprint: someone may be intercepting the connection. Only if the administrator confirms the key changed, remove the old line from `known_hosts` (`ssh-keygen -R host`) and connect again.

Buttons: **Connect**, **Save** (updates the shown connection, renamed if you changed its name; a new one is added when none is shown), **Save as** (adds the fields as a new connection under a new name, leaving the shown one as it was), **Delete** and **Cancel**. Connecting does not save.

---

## 3. Passwords and Passphrases Asked When Needed

A connection that needs a secret Pairee does not have opens a small **Authentication** prompt while the connection runs in the background:

* an SFTP server that accepts passwords when no key, agent or password worked;
* the passphrase of an encrypted SSH key (the configured key file or a default key in `~/.ssh`);
* the password of an FTP, WebDAV or S3 connection that has a user but no stored password, or whose password was rejected;
* Git fetch, pull and push with an encrypted key in `~/.ssh`.

What you type is masked. `Enter` sends it, `Esc` cancels (the connection then stops with a message). Passwords typed there are used for that login only; save them in the connection to keep them. The passphrase of a key file is remembered until Pairee closes, so connecting again with that key does not ask again; to keep it across runs, type it in the connection's **Passphrase** field with **Save password** on.

---

## 4. Working on a Remote Panel

The panel title shows the protocol and the server, e.g. `[FTP: user@host]`. An S3 panel shows the bucket and the server it is on, e.g. `[S3: photos (minio.lan:9000)]`, never the access key.

* **Navigation:** `Enter` opens folders, `Backspace` / `..` goes up. On SFTP, symbolic links show as what they point to, as on local panels: a link to a folder opens as a folder, a link to a file shows the file's size and date, and a broken link stays a link, marked with `!` in the error color.
* **F5 / F6 (Copy / Move):** between a remote panel and a local one, or between two remote panels of any protocol. Transfers run in the background with the transfer panel's progress, conflict questions, retries, verification and resume. A move within one connection is a server-side rename (and can be undone). Symbolic links between the local disk and an SFTP server (OpenSSH) are recreated as links with the same target, broken ones too, unless the copy follows or skips links. FTP, WebDAV and S3 cannot hold links: there a link to a file is copied as the file, and links to folders and broken links are left out; the job then ends with a warning that names them instead of as a success.
* **Modification times** of uploaded files are kept (with *Preserve timestamps*) where the protocol can set them: always on SFTP; on FTP when the server lists `MFMT` or `SITE UTIME` in `FEAT` (ProFTPD, Pure-FTPd, FileZilla Server...; vsftpd has neither); on WebDAV when the server lets `getlastmodified` be written, or `lastmodified` as Nextcloud and ownCloud take it (Apache `mod_dav` and nginx do not). Elsewhere, and always on S3, an uploaded file gets the time of the upload.
* **Rename (`Shift+F6`; `F2` in the Standard preset), F7 (Make folder), F8 (Delete):** on the server (delete is not undoable).
* **F3 / F4:** view, or edit through a temporary local copy that is uploaded when saved (the server copy is checked for changes first).
* **Ctrl+A (Attributes):** SFTP only.
* Auto-refresh polls remote folders only with `auto_refresh_ssh` on.

---

## 5. Where Secrets Are Kept

Passwords, key passphrases typed in the Password field and S3 secret keys of connections with **Save password** on are stored in the system keyring (Windows Credential Manager, macOS Keychain, Secret Service on Linux), never in `config.toml`; the dialog's **Save password** row names the place. If the keyring cannot be used they are kept for the session only, unless `passwords_in_config = true` is set under `[security]` in `config.toml`. With **Save password** off (`save_password = false` in the connection's `[[connections]]` entry) nothing is stored and the password is asked on each connect. Connections saved by earlier releases keep saving their password, as before. If the keyring cannot be read at startup (locked, temporarily unavailable), the saved password is left untouched and read again when you connect.

Connections saved by older releases (`[[ssh_presets]]`) are read as SFTP connections and their keyring entries are moved automatically.

---

## 6. Disconnecting

**`Left`** / **`Right`** → **`Disconnect`** (`Ctrl+Alt+Q`; `<leader>sd` in the Neovim preset) returns the panel to the local disk and closes the connection, unless another panel or tab still shows it. Choosing a local drive in the drive menu (`Alt+F1` / `Alt+F2`) or another folder also returns the panel to the local disk; that connection is then closed once no panel or tab has shown it and it has had no traffic for 30 seconds. Transfers and commands still running keep it open, and it opens again, without asking, if something needs it later (an undo, going back in the folder history).

On SFTP, commands run on a remote panel (the command line and its terminal) use the panel's own SSH session, as a new channel: they do not log in again.

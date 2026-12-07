# hash-check

Verify downloads and copies without leaving the panels. Put the cursor on a
file and run one of the commands below (they are also in the command palette,
`Ctrl+Alt+P`).

## Commands

**Copy file hash** — `Ctrl+Alt+e s` (Neovim `<leader>ps`, yazi `Alt+p s`).
Copies the hash of the file under the cursor to the clipboard (SHA-256
unless the settings say otherwise).

**Compare file with a hash...** — `Ctrl+Alt+e m` (Neovim `<leader>pm`,
yazi `Alt+p m`). Asks for the expected hash (paste it from the download
page) and says whether the file matches. MD5, SHA-1, SHA-256, SHA-384 and
SHA-512 are told apart by their length; a `sha256:` prefix and a trailing
file name are ignored.

**Verify checksum list** — `Ctrl+Alt+e v` (Neovim `<leader>pv`, yazi
`Alt+p v`). With the cursor on `SHA256SUMS`, `*.sha256`, `*.md5`... checks
every file it lists (in the same folder) and shows a report in the Quick
View (`Ctrl+Q`): failed, missing and unreadable files first. The Quick View
keeps showing the last report of that list until the list changes.

Checksum lists may use the GNU format (`<hash>  <file>`, `<hash> *<file>`)
or the BSD one (`SHA256 (<file>) = <hash>`); blank lines and lines starting
with `#` are ignored.

Rebind the commands in `keybindings.toml` with their ids:
`plugin.hash-check.copy`, `plugin.hash-check.compare`,
`plugin.hash-check.verify`.

## Settings

Open the Plugin Manager (`F11`), select hash-check and press `c`:

- `algorithm` (default `sha256`): hash copied by *Copy file hash*: `md5`,
  `sha1`, `sha256`, `sha384` or `sha512`.
- `uppercase` (default `false`): copy hashes in uppercase.
- `max_entries` (default `1000`): most entries of a checksum list that are
  verified.

## Requirements and permissions

The hashes are computed by the system's tools, so the plugin must be trusted
(`t` in the Plugin Manager): `sha256sum` and friends (GNU coreutils) on
Linux, `shasum` and `md5` on macOS and the BSDs, `certutil` on Windows. In
Secure Mode only these programs may run. It works on local folders only.

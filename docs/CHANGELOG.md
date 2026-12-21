# Changelog

All notable changes to Pairee will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/):

- `Added` for new features.
- `Changed` for changes in existing functionality.
- `Deprecated` for soon-to-be removed features.
- `Removed` for now removed features.
- `Fixed` for any bug fixes.
- `Improved` for performance or UX improvements.

---

## [v0.16.0] - 2026-12-21

### Added

- **Start folders:** Settings › Interface chooses the folder each panel opens at startup: the home folder, the folder Pairee starts in, or the last folder used. By default the left panel opens the home folder and the right one the last folder used (home the first time).
- **Transfer Engine:** an option (Settings › System, off by default) folds the expanded Transfer Engine back into its bar once every job has ended without errors.
- **New file:** a file made with Shift+F4 opens in the editor (Settings › Editor, on by default).
- **Keyboard shortcuts:** the dialog explains its marks (● changed by you, ⚠ shared key, ∅ no key, ≈ some terminals cannot send the key).
- **Help:** F1 opens the help at the section for where you are: the viewer, the editor, a terminal screen, or the dialog on top (copy, search, Git, settings, connections...); Esc returns to that dialog.
- **Messages:** successes (a commit, a checkout, a saved setup, a copied path, reloaded syntax definitions, an installed plugin) are short messages in the bottom-right corner that go away by themselves instead of a box to close. Plugins get them with `level = "success"` or an `"info"` `timeout`, which is now honoured.
- **Copy conflicts:** the dialog says when both files are identical (same size and date, or the same hash when verifying files up to 64 MiB) and offers `i` *Skip identical*, which skips that file and every later identical one while still asking about the others.
- **Find file:** the folder searched can be typed in the dialog (`~` and relative paths work); `F3`/`F4` view or edit a result and return to the list; `P` sends every result to the active panel, named by its path below the folder searched.
- **Panels:** named pipes (`|`), sockets (`=`) and devices (`#`) are marked before their names on local panels, as `ls -F` does (*Mark pipes, sockets and devices*, `special_file_marks`).
- **Hidden panels (Ctrl+O):** show what the last command printed, as Far's user screen, even after its terminal screen closed (*Show the last command's output behind hidden panels*, `show_last_output`).
- **Git log:** branches and tags are named next to their commits (`git_log_refs`), an optional commit graph column (`git_log_graph`; the history is then read in graph order, which takes longer on very large repositories), and `d` shows the commit's author, date and whole message before its diff, as `git show` (`git_diff_commit_header`).
- **Settings → Colors:** the theme is previewed on the whole screen while you go through the themes (`Esc` goes back to the one you had), and your own `themes/*.toml` are listed after the built-in ones.
- **Settings → Colors → Terminal colors** (`color_depth`): detected by default; on a terminal without 24-bit color the exact theme colors become the nearest of its 256 or 16 colors.
- **Compress (Shift+F1):** choose the format (zip, tar.gz, tar.zst or 7z; a name typed with one of these extensions picks it), the level (fast, normal, maximum) and, for zip and 7z, an optional AES-256 password (7z encrypts the names too). A password is never dropped: a tar name with one is refused. Pipes, sockets and devices inside packed folders are skipped and listed instead of hanging the job, and a retried compress keeps its format, level and password.
- **Archives:** `.tar.zst` / `.tzst` are read natively: they open as folders and can be changed like the other tar formats.

### Improved

- **Delete:** the question names a single item (“Move the file "report.pdf" to the trash?”) instead of "1 file(s)".
- **Compress:** the tagged items are untagged once the archive is queued, as copy and move do.
- **Rename:** only the name is selected, without its extension: typing replaces `report` and keeps `.pdf` (`Ctrl+A` selects it all). The label reads “New name for "report.pdf":”.
- **Git panel:** the `[staged]`, `[staged+]` and `[remote]` labels are translated.
- **Find file results:** paths are shown relative to the folder searched, a content search shows the first matching line and its number, and the title says what was searched (name, text or both).
- **Find duplicates:** files are named by their path below the panel's folder, and the smallest-size field says its unit (bytes, or `4 KiB`, `10 MB`).
- **Terminal screens:** the title says how a program ended: *failed, code 2* with its exit code, or *ended by signal 9*, instead of just *failed*; the Screens list shows the same instead of always *done*.

### Changed

- **Defaults:** new installations sort names naturally (*Treat digits as numbers*: `file2` before `file10`) and send deleted items to the trash (*Delete to Recycle Bin*); Shift+Delete still deletes permanently. Existing settings files keep their values.
- **Compare folders:** the differences are tagged in the right panel too (what exists only there, and what differs); *Folder compare tags both panels* (`compare_mark_both_panels`) turns it off.
- **Find duplicates:** version-control folders (`.git`, `.hg`, `.svn`) are skipped by default (a checkbox in the options); a folder you selected is still searched.
- **File information (Ctrl+L):** shown in the passive panel and following the cursor, as in Far (*File information in the passive panel*, `info_in_passive_panel`; off, the window as before). It now also shows permissions, owner and group on the local disk, the disk's free space and the kind of special files, with the date as the panel writes it.
- **Colors:** the built-in `slate` theme now uses the Pairee palette (the blue of the logo on its navy) as exact `#RRGGBB` colors, so it looks alike in every terminal, with more contrast on borders, dim text and the cursor bar. The default file type colors are exact too, and none is yellow any more.
- **Tagged files** have their own background (`marked_bg`, new and optional in theme files) and bold text, so they never pass for a file type of a similar color; the cursor over a tagged file is a bar of the tag color.
- **Attributes (Ctrl+A):** read, write and execute boxes for owner, group and others, plus setuid, setgid and sticky, kept in step with the octal mode (arrows move, `Space` or a click toggles); the dialog also shows the group and the last access date, and fits its content instead of a share of the screen.
- **Drive list (Alt+F1):** each drive shows its file system, free space and size (and its name on Windows); a drive that does not answer in time is listed without them.
- **Task list (Ctrl+W):** a processor column (Linux), sorting by PID, processor, memory or name (`s`), kernel threads hidden unless shown with `h`, and the hint says `[r] Restart process`, since it restarts the process, not the list.
- Dependencies updated to their latest versions (git2 0.22, sevenz-rust2 0.29, quick-xml 0.43 and libunftp 0.27 among them); Zstandard archives use the zstd library.

### Fixed

- **Help:** the in-app help (English and Spanish) matches the program again: the keys of each preset for undo, redo, new tabs, folder sizes, disk usage, multi-rename and the Git panel, the columns of each view, the conflict options, the plugin manager keys, the themes and the plugin API examples.
- **Plugin developer tools:** the description of the Lint option says what it checks; it claimed to validate the Lua syntax, which it does not.
- **WinGet:** the privacy link of the package opens the privacy policy instead of the license.
- **Panels hidden (Ctrl+O):** the command line and the key bar stay at the bottom and a command's output, the viewer and the editor get the screen; they were drawn in zero rows.
- **Menus:** an entry shows only the shortcut the active keymap binds to its action; entries showed fixed keys that ran something else in some presets (Standard: "Show long names Ctrl+N" made a folder, "User menu F2" renamed). Right in an open submenu moves to the next menu. The menu bar no longer shows a piece of the panel title beside the clock.
- **Cursor:** after F7 or Shift+F4 the cursor is on the new folder or file (on `a` for `a/b/c`), and after a rename it follows the renamed file. A nested `a/b/c` is one undo step.
- **Inactive panel:** its cursor row is readable (the type colors gave red or blue text on grey); so is the cursor row of the Git panel.
- **Viewer:** the cursor line drops the syntax colors (text on the bar was invisible); the matches of the last search stay marked; a hit already on the page moves the cursor without scrolling; F4 says "Text" in the hex view; an image shows its size in pixels and its format instead of "UTF-8", without the text-only keys.
- **Help:** Markdown tables are drawn as aligned columns, code without backticks, one blank line between blocks; the document list is wide enough for its titles.
- **Panels:** in a narrow terminal the Full and other column views leave out the columns that do not fit instead of cutting them ("4.8" without unit, "19/12/202"); a long name ends with `…` in every view; `..` shows no attributes in the Detailed view instead of `?????????`.
- **Transfer Engine:** the file list shows paths relative to the job and cut from the left, so the file name is visible; a finished job no longer shows "0 B/s | ETA --"; a delete job shows its folder instead of an empty "Dest:"; a conflict selects the job that asks; the conflict dialog is wide enough for its answers and never splits one.
- **Compress:** the name offered is the file's name without its extension, or the folder's name for several items (it was "file.txt" + ".zip" of the first item).
- **Find file:** the results are sorted by path when the search ends; going to a result in the folder already shown keeps the tags.
- **Compare and synchronize folders:** the lists follow "treat digits as numbers"; long names are cut with `…` instead of hiding the status or running to the border.
- **Folder tree:** tree lines (`├─`, `└─`, `│`) show the nesting instead of a `▶` on every folder.
- **Git panel:** "Abort" is offered only while a merge, cherry-pick or revert is in progress; the commit prompt says it commits the staged changes.
- **Terminal screen:** F8 Kill is hidden once the process ended.
- **Plugins:** an empty Installed tab says how to install one.
- **SFTP:** a refused connection and an unreachable host are reported as such, not as a timeout.
- **Texts:** "Discard" key label (was "Discar"), "Carpeta" for F7 in Spanish, "1 marcado" in the singular, error boxes titled "Error", Spanish titles in sentence case, padded title of the attributes dialog, no colon in the "Internal editor" settings header, and the Spanish viewer title no longer names F2 for the hex view (it is F4).

---

## [v0.15.0] - 2026-12-09

### Added

- Viewer as administrator (Linux and macOS): with *Request administrator rights: For reading* on, `F3` on a local file you may not read offers to read it with `sudo` (the same *Privilege Elevation* dialog as for folders; `sudo` asks for the password outside the interface) and then shows it read-only, with *Read as administrator* in the status line. While `sudo` remembers the password the file opens straight away.

### Improved

- Command palette: matching is stricter. Every typed word must be found at the start of a word, inside a word, or letter by letter at word starts (`cpth` finds *Copy path*), and those matches come first in that order; letters picked one by one out of unrelated words no longer match, so "trash" no longer lists *Right / Left folder to command line*.
- Command palette: an action can also be found by other words of its own, in each language: "configuration" (or "configuración") finds *Settings*.
- Folder shortcuts dialog: its help also names the key that, followed by the digit, goes to a shortcut where `Ctrl+Alt+1`…`9` do not reach Pairee (`Ctrl+Alt+H` in the built-in presets), as the active keymap binds it.
- Neovim and yazi presets: the empty command line names, at its right, the keys that open the command line, the command palette and the shortcuts list (Neovim: `! command line · : palette · Space ? keys`), and the Neovim description in the first-run preset chooser mentions `:` and `!`.
- Clock (Settings › Interface): with the menu bar hidden it is shown over the top-right corner of the panels instead of only while a menu is open. It shows hours and minutes and now moves on by itself; before, the time (with seconds) changed only when something else repainted the screen.
- File information (`Ctrl+L` in Norton, `K` in Neovim, `i` in yazi): the key that opens the window closes it again, and its last line names that key with `Enter` / `Esc`.
- Quick filter: the panel title shows it while it is on (`[quick: rep]`), and `Esc` in its prompt now clears it, also a filter kept earlier with `Enter`, instead of bringing back the previous one. It still dims the entries it does not match and lists its matches first, as the help now describes.
- Panels: a tagged (and so measured) folder that holds no bytes, such as an empty one, keeps its `<DIR>` label in the size column and the status line instead of showing "0 B" like a file; a folder with content shows its computed size as before.
- Panels: symbolic links are told apart by a mark before the name: `~` before a link to a folder, `@` before a link to a file and `!` before a broken link, which is also shown in the error color. Compressed tarballs under their short names (`.tgz`, `.tbz2`, `.txz`, `.tzst`...) and other archive types (`.lz`, `.lzma`, `.cab`, `.jar`) are colored as archives like `.zip` and `.7z`; a saved configuration with the previous default rule gets them too.
- Refresh (`Ctrl+R`; `Ctrl+L` in the Neovim and yazi presets) also clears and repaints the whole screen, so it wipes what an external program left on it, besides rereading both panels.
- `< value >` selectors change with `←` and `→` as well as `Space`: every one of the Settings dialog (Mouse, keymap preset, theme, language, sizes...), the direction of *Synchronize folders* and the hash of *Find duplicates*. `→` steps forward and `←` back. In *Synchronize folders*, `Enter` on an option row now starts the comparison, as in the other dialogs, instead of changing it.
- Self-update: the dialog shows each phase of the update (download in MB with a percentage even when the server sends no size, then checksum and signature verification, then install), and a failed check says why. Closing the dialog while an update runs no longer hides it: the update badge or "Check for updates" reopens it with its progress.
- Text fields in every dialog: a proposed value (the Copy and Move destination, the name of a new archive or link, *Save as*, the text to find in the editor) opens selected, so the first character typed replaces it instead of being added to it; an arrow, `Home` or `End` keeps it and moves the cursor. The shell's line-editing keys work in every field, the viewer's search included: `Ctrl+A` selects all, `Ctrl+U` / `Ctrl+K` delete to the start / end, `Ctrl+W` the previous word, `Ctrl+Backspace` and `Alt+D` / `Ctrl+Delete` the previous / next word or path component.
- Folder tree (`Alt+F10`, and `F10` in the Copy / Move dialog): it lists folders only, and goes up: `Backspace` or `Enter` on `..` show the tree of the folder above, up to the root, with the cursor on the folder it came from. A copy destination can now be picked outside the folder the tree opened at.
- Delete (F8): the confirmation says what will happen. A permanent deletion (the default, with *Delete to Recycle Bin* off) asks *Permanently delete 1 file(s)? This cannot be undone.* under the title *Delete Permanently*, and sending to the trash asks *Move 1 file(s) to the trash?*; before, both asked the same "Do you really want to delete…".
- Extract (`Shift+F2`, *Extract* in the context menu): asks where to unpack, proposing the other panel's folder; a relative path is taken from the archive's folder. When the other panel shows an archive or a remote folder, the archive's own folder is proposed and the dialog says why, instead of refusing with a generic "not available on this panel" message; *Extract to other panel* in the archive commands menu says so in words too.
- Rename (`Shift+F6`) and the panel filter: the current name, or the mask in use, opens selected like the other proposed values, so typing replaces it instead of being added to it; an arrow, `Home` or `End` keeps it. Renaming to the name without its extension (`cW` in Neovim, `r` in yazi) still puts the cursor before the extension.
- Git panel: `v` on a branch (local or remote) or a tag shows its history on the Log tab, named in the tab (`Log: feature`), so commits of another branch can be looked at and cherry-picked (`c`) onto the current one; `v` on the Log tab goes back to the current branch. A hard reset (`h`) now warns that uncommitted changes to tracked files are lost for good.
- Locked tabs: closing one (*Close tab*, `Ctrl+Alt+W` in Norton, or a middle click on it) asks first, naming the tab; a tab that is not locked still closes at once.
- Viewer search (`F7`): `Enter` searches and closes the dialog, so the match (or *Not found* in the status line, now highlighted) can be seen; `F3` / `n` go to the next match and the new `Shift+F3` / `N` to the previous one. `F3` with no search yet opens the search dialog.
- Editor: files in other encodings (Windows-1252, ISO-8859-x, Shift-JIS, UTF-16...) open in the encoding the viewer detects, the status line names it, and saving writes it back in that encoding (a character it cannot store is reported instead of saved). Before, any file that was not UTF-8 was refused. Binary files are still refused.
- Editor: leaving with unsaved changes asks *Save*, *Discard* or *Cancel* (`Enter`/`S` saves and closes, `D` discards, `Esc` goes back to the editor) instead of only offering to discard them.
- Task list (`Ctrl+W`) and drive list (*Commands › Hotplug devices*, `Alt+F1` / `Alt+F2`): while open they are read again every two seconds, keeping the filter and the cursor, so processes that start or end and drives that are plugged in show without reopening them. On Linux the drive list now includes the disks mounted below `/media`, `/run/media` and `/mnt` (USB drives) and mounted network shares; on macOS the volumes in `/Volumes`.
- FTP and WebDAV uploads keep the file's modification time where the server can set it: FTP with `MFMT` or `SITE UTIME`, whichever the server lists in `FEAT` (before, `MFMT` was sent to every server and failed on those without it), WebDAV with `PROPPATCH` of `getlastmodified`, or `lastmodified` as Nextcloud and ownCloud take it. Servers that can do neither (vsftpd, Apache `mod_dav`) are asked once per connection; the help lists the limitation.
- Connection dialog (`Ctrl+Alt+R`): a new **Save password** row says where a saved password, key passphrase or S3 secret key goes (*in Secret Service*, *macOS Keychain* or *Credential Manager*; *config.toml (plain text)* when there is no keyring and `passwords_in_config` is on; or that it cannot be saved without a keyring). `Space` turns it off for a connection: then nothing is stored, a password saved before is removed from the keyring and it is asked on each connect. It is on for existing connections, as before.
- SFTP: the passphrase of an encrypted key is asked once per run: connecting again with that key (a new connection, a restored tab) uses it without asking until Pairee closes. To keep it across runs, type it in the connection's *Passphrase* field with *Save password* on.
- Connection dialog: **Save as** saves the fields as a new connection under a new name and leaves the shown one as it was (**Save** keeps updating, or renaming, the shown connection). Only the fields a protocol uses are shown: **Key Path** for SFTP only and **Port** for every protocol but S3; the password field of an SFTP connection with a key file is labelled **Passphrase**.
- SFTP: commands run on a remote panel (the command line and its terminal) open a channel on the panel's SSH session instead of logging in again, and **Left** / **Right** → **Disconnect** now has a key, `Ctrl+Alt+Q` (`<leader>sd` in the Neovim preset).
- Plugin Manager: it opens at once with the installed plugins read from disk, without contacting the plugin registry. The registry index is downloaded when the Search tab is opened or on `r` (`Ctrl+R` on the Search tab), and reused for 15 minutes; until then the update badges are not shown and the details say *Not checked*. A registry that cannot be reached is now reported on the Search tab instead of showing an empty list. Installing and updating still download and verify the index every time.
- Copy and move (F5, F6): when the job ends, the entries it copied or moved are no longer tagged in the source panel; the ones that failed or were skipped stay tagged, so what is left can be seen and tried again.

### Changed

- User menu (`F2`): the `[commands]` of `usermenu.toml` are listed together with the built-in entries instead of replacing all of them. A command with the key of a built-in entry replaces that entry, and `show_defaults = false` at the top of the file lists only your commands, as before.
- Plugins: trust follows the code. When a plugin's code comes from a different source (installed or updated from the registry over a copy made by hand or installed locally, local code installed over a registry plugin, or a registry plugin's folder replaced by hand), its trust is reset so the new code runs sandboxed, and the install message, or a warning when Pairee starts or the Plugin Manager opens, says why. A registry plugin whose folder was replaced by hand then shows as copied by hand (`[M]`). Updating a registry plugin from the registry keeps its trust, as before.
- Dependencies updated to their latest versions (notify 9, ansi-to-tui 9, windows-sys 0.101 among them).
- FTPS connections, and on Linux and macOS every HTTPS one (updates, the plugin registry, WebDAV, S3), use the aws-lc-rs cryptography library instead of ring, whose rustls provider is deprecated, and offer the post-quantum key exchange X25519MLKEM768 first; servers without it keep using the classic ones.
- Package descriptions and general documentation describe Pairee on its own. Keyboard preset names and shortcuts are unchanged.

### Fixed

- Settings: a `config.toml` from an older release no longer ends up with the old and the new name of an option at once, which made the next start fail with "duplicate field `connections`", fall back to the default settings and run plugins in Secure Mode. A file already in that state loads again, with the new name's value, and is cleaned up the next time the settings are saved. It affected `ssh_presets` / `connections`, `mouse_support` / `mouse` and `ssh_passwords_in_config` / `passwords_in_config`.
- Delete to the trash (Linux): a folder inside a read-only folder is refused without touching it. When the trash was on another disk its contents were moved there before the error, leaving the folder empty in its place.
- An error message no longer closes on a click outside it (warnings and notes still do): the click that brings the terminal back into focus, after a sudo prompt for instance, closed the error before it could be read.
- SFTP: **Disconnect** closes the SSH session instead of only returning the panel to the local disk, and a session no panel or tab shows any more is closed after 30 seconds without traffic. Before, every connection opened in a run stayed logged in on the server until Pairee closed.
- Self-update: "Checking for updates..." and "Downloading..." no longer freeze until a key is pressed. The result of the check and the download progress now repaint as they arrive.
- Terminals with the kitty keyboard protocol (kitty, WezTerm, Ghostty, foot, recent Alacritty): capital letters and the symbols typed with Shift (`A`, `_`, `:`, `!`, `~`...) reach the command line, the editor and every text box again, and Caps Lock works.
- Terminals without the kitty keyboard protocol: the Norton keys redo with `Ctrl+Alt+Y` too, since those terminals send `Alt+Shift+Backspace` as `Alt+Backspace`, and the F-key bar no longer stays on the Shift or Alt row after a capital letter or an `Alt` shortcut.
- Menu bar (F9): each entry of a menu has its own underlined letter in English and Spanish. The letter of *Redo* opened *Delete*; a letter that a translation still repeats now moves between those entries instead of running the first one.
- Menu bar (F9): the drop-downs are as wide as their longest entry, so shortcuts such as `Ctrl+F12` and `Ctrl+Alt+R` are no longer cut (a cut `Ctrl+F12` read as `Ctrl+F1`), and a drop-down at the right edge moves left to fit.
- File attributes (Ctrl+A): saving no longer makes the file writable by everyone (`600` became `622`, `644` became `666`). The typed mode is applied exactly, and the read-only flag changes the mode only when it is toggled.
- File attributes (Ctrl+A): a key that is not an octal digit (`8`, `9`, a letter) is refused with a notice under the mode instead of being dropped silently, and `Enter` with fewer than 3 digits saves nothing and says so; before, typing `689` saved mode `006`. Saving the mode unchanged or with the field empty still leaves it as it was.
- Create folder (F7): an error says what went wrong (for example that the folder already exists) instead of always "Permission denied", retrying as administrator is offered only when the system denies access, and a nested path such as `a/b/c` creates every missing folder (undo removes them one at a time).
- Copy and move (F5, F6): copied folders keep the modification time of the original folders, like the files in them, when keeping times is on. Folders that were already at the destination keep their own.
- Copy and move (F5, F6): with *Copy files access mode* on, copied folders keep their permissions like the files in them, so a private `700` folder no longer becomes `755`; a folder that refuses writing (`500`) still gets its files, as its mode is set after them. A copy or move as administrator (sudo) also keeps the permissions and modification time of the folders it creates, also when it repeats only the files the system refused (a private folder copied into `/opt` was left `755` with the time of the copy). Folders that were already at the destination keep their own.
- Editor (F4): a file you may write is saved even when its folder is read-only (it is rewritten in place, as other editors do), and a failed save says why (for example "Permission denied").
- Git panel: the Log tab shows commit dates in the local time zone, as the panels and `git log` do, instead of in UTC (a commit made in the evening could show the next day).
- Copy and move (F5, F6): the conflict dialog wraps a long destination path over several lines like the source path, and grows to show it whole with its size and date, instead of cutting it at the border.
- Quick View (`Ctrl+Q`): while it is open, typing goes to the command line again, and so does a paste: the letters were lost and the space marked the file under the cursor. With the line empty the arrows, `Insert` and the other panel keys still go to the panel, `PgUp` / `PgDn` still scroll the preview, and `Esc` clears a typed line before it closes the Quick View.
- Quick View (`Ctrl+Q`): entering or leaving a folder with `Enter` shows the entry under the cursor in the new folder once it is listed; before, the quick view (and a plugin's preview in it) kept showing the entry of the folder left until the cursor moved.
- Plugin Manager › Developer Tools: the box to pick the active development plugin is as wide as its title, which Spanish cut ("Elegir el plugin en desarrollo ac"); the screen list and the viewer's encodings list are widened the same way, never past the screen.
- Plugin Manager › Search Registry: the rows fit the list, so the *Version* column title (*Versión* in Spanish) and the versions under it are no longer cut by two letters at the border.
- Plugin developer tools: `pairee developer lint` and *Verify* report as an error a plugin name or author that packaging refuses (only letters, digits, `_` and `-`, so not `QA Tester`), with the same message, instead of saying no issues were found. `pairee developer lint` then exits with an error, so a script stops there.
- Spanish translation: the messages address the user as *usted* throughout, as most of them already did; the shortcuts editor, the Plugin Manager and a few other messages mixed in *tú* ("Pulsa") and *vos* ("usá"). The Spanish help pages, the Spanish README and the Spanish plugin developer guide now use *usted* too, and a typo ("desselecciona") is fixed.
- The context menu (`Shift+F10`), the drive list, the hotlist, the folder shortcuts, the archive commands, the sort modes and the user menu show their title with a space on each side after the corner, like the other dialogs, instead of stuck to the corner.
- Drive list (`Alt+F1` / `Alt+F2`): a long mount path widens the list past its panel, up to the width of the screen, instead of being cut at the edge of the box; only a path wider than the screen is shortened, with `…` at its start.
- Delete (F8): the confirmation of a folder deletion keeps the blank line above the buttons, as for files; its longer message now makes the dialog taller instead of pushing the line out.
- Synchronize folders: the dialog is wide enough for its longest direction, so with *Mirror Left → Right (deletes extras)* the help "(Space or ←/→ change it)" is no longer cut at the border.
- Synchronize folders: a long folder path in the *Left* and *Right* rows is shortened from its start with `…`, as in the panel titles, so its end shows, instead of being cut at the border.
- ZIP archives: entry times are read and written in local time, as other zip tools do, so they no longer show shifted by the time zone. An entry's extended (UTC) time is used when it has one, compressing (Shift+F1) keeps each file's time and permissions instead of storing the time of compression, and files extracted from an archive keep their time.
- Print file (Alt+F5, Files menu): prints the selected files, or the one under the cursor, with `lp` or `lpr` (macOS and Linux) or the program registered to print them (Windows), and always says what happened: sent, the print command's error, or that no print command is installed. It did nothing before.
- Git panel › Log › create tag (`t`): the prompt names the selected commit (`Enter tag name for commit '81797c4':`) instead of a literal `'{}'`.
- Git panel: the "Confirm Git Action" dialog wraps its message and grows to fit it, so the warnings at the end of long confirmations (abort merge, reset, discard, delete branch, rebase...) are no longer cut off.
- Git panel and Transfer Engine: the key help at the bottom wraps onto more lines instead of being cut, so the Git *Status* tab shows `[f] Fetch  [l] Pull  [u] Push` and the Transfer Engine shows `[Esc] Minimize`.
- Git: the author name and e-mail set in Settings › Git are used for every commit Pairee makes, not only the commit dialog: merges (also from a pull), reverts, stashes and annotated tags are made by that identity, and cherry-picks and rebases keep their authors and are committed by it.
- Clipboard on X11 (and Wayland through Xwayland) without a clipboard manager: copied text (commit hashes, file names and paths, editor selections...) can be pasted in other programs. Pairee keeps serving it until another program copies something, and hands it to the clipboard manager, if one runs, when it exits. Before, the text was dropped right after "Copied to clipboard" was shown.
- Task list (Ctrl+W): ending (`Del`, `k`) or restarting (`r`) a process asks first, naming it and its PID. Enter asks it to end (SIGTERM, so it can clean up) and `F` forces it (SIGKILL); before, both sent SIGKILL at once. Only a row the filter shows can be picked: with a filter that matches nothing, nothing is selected (before, the keys acted on a hidden row, such as PID 1). A restarted process runs detached from Pairee, so its output no longer garbles the screen and it outlives Pairee.
- File associations (Enter with *Use external command when opening files with Enter*): the program no longer runs on top of the interface. A rule marked as a terminal program (`T` in the associations editor, the new *Terminal* column) gets the terminal as the command line does: the interface is suspended while it runs and repainted after it. Any other program starts detached, with no terminal, so its output no longer appears over the panels and it cannot read Pairee's keys; it is no longer left a zombie, and one that cannot start is reported.
- Terminals with the kitty keyboard protocol (kitty, WezTerm, Ghostty, foot, recent Alacritty): a full-screen program Pairee hands the terminal to (a file association marked as a terminal program, the external viewer or editor, `sudo`) gets the keys again, so `q` quits `less` and `vim` can be typed in. Pairee now takes its keyboard settings off the terminal while the program runs, on exit and after a crash, and puts them back when it returns.
- Closing the terminal window while Pairee runs ends it quietly, as `SIGHUP` should: it no longer panics on the way out (writing to the closed terminal) and no longer sends a false "fatal" error report when error reports are on. A terminal lost while drawing or reading keys also ends Pairee normally, with the session saved.
- Plugins: results that arrive in the background repaint the screen at once. The Plugin Manager no longer stays on "Loading registry index…" (and its spinner turns), plugin notifications and dialogs appear when they are sent, and Developer Tools progress and results show as they come, instead of waiting for a key press. The end of a transfer and a copy conflict also repaint at once.
- Panels: the status and totals lines under each panel are painted in the panel colors across their whole width, not only behind their text (visible with the `classic_blue` theme). `classic_blue` dialogs are now dark navy with white text, so their titles, hotkeys, section headings and messages are readable (on the light gray background they were nearly invisible), and the theme selector reads "Theme: < … >" instead of "Theme:: < … >".
- Settings › Panel › *Allow reverse sort modes* does what it says: when on, choosing the sort mode a panel already uses again (`Ctrl+F3`...`Ctrl+F11` or the *Sort by* menu) reverses the order. Before, the box edited the saved sort direction, which *Save setup* and the restored session overwrote, so it seemed to do nothing. It is off by default, which keeps the previous behaviour. Choosing another sort mode sorts by it in ascending order (`Ctrl+F3` from `X▼` gives `N▲`).
- Panels: in reverse order the folders stay at the top of the list; reversing orders the folders among themselves and the files among themselves, instead of moving the folders below the files.
- Panels: sorted by extension (`Ctrl+F4`, `X▲` / `X▼`) the folders are listed above the files, as in the other sort modes, instead of mixed with them by extension (in reverse order they ended up below the files). *Sort folder names by extension* now only orders the folders among themselves.
- Compare folders: the results list can be walked with the arrows, `PgUp` / `PgDn`, `Home` / `End` and the mouse wheel, and shows a scrollbar, so results that do not fit in the window can be reviewed. Before, the cursor stayed on the first row.
- Panel filter (Commands › File panel filter, `Ctrl+Alt+I`): the mask hides only files, so folders stay listed and can still be opened, and the panel title shows the active filter (`[filter: *.jpg]`) in every folder it applies to, so a filtered panel no longer looks empty. The prompt text is no longer cut.
- S3: creating a folder (F7) and uploading an empty file work on AWS S3, MinIO and other stores that require a length. Requests without a body (folder markers, empty files, renames, starting a large upload) now send `Content-Length: 0` instead of failing with "HTTP 411 Length Required".
- S3: the panel title shows the bucket and the server it is on (`[S3: photos (minio.lan:9000)]`) instead of the Access Key ID, and the remote URLs plugins see leave the access key out.
- SFTP: a connection with an empty *Folder* opens in your home folder on the server (where `ssh` starts) instead of `/`.
- SFTP: symbolic links show as what they point to, as on local panels. A link to a folder (such as `/bin` → `usr/bin` on modern Linux servers) lists and opens as a folder with `Enter`, a link to a file shows the file's size and date, and a broken link stays a link. Before, every link looked like a file of a few bytes and `Enter` opened the viewer with an error.
- SFTP: connecting to a server whose host key is not in `~/.ssh/known_hosts` (or without that file) no longer just fails. Pairee shows the server, the key type and its SHA256 fingerprint (as `ssh` prints it) and asks whether to accept the key once, accept it and save it to `known_hosts`, or reject it (the default). A key that changed for a known server is still always refused, now with a warning that shows the new key's fingerprint and the file to fix.
- Administrator mode (sudo): after a few elevated operations or rereads the terminal no longer drops out of raw mode, leaving keys echoed as `^[[A` and Pairee deaf to everything but `Ctrl+C`. Handing the terminal to `sudo` and taking it back are always paired, also when two elevations overlap or one fails, Pairee no longer paints while `sudo` owns the terminal, and the whole screen is painted again afterwards.
- Reading folders as administrator (Linux and macOS): it no longer needs `python3` (Pairee lists the folder itself, so only `sudo` is needed, and a missing `sudo` is named). Pairee asks before reading a folder as administrator, and `sudo` asks for the password on a clean screen, after which Pairee is painted again instead of staying blank. Rereads reuse the credentials `sudo` remembers instead of asking for the password every time, and an automatic reread never asks on its own. Hidden files of such a folder follow the "show hidden files" setting.
- Administrator mode for modification: every operation the system refuses for lack of permission behaves the same way. With *Request administrator rights: For modification* on, a refused rename, permanent delete, copy or move is retried with administrator rights at once (rename used to fail with a plain error, and only with the setting off was it offered); with it off, Pairee asks first. Copy and move can now be retried as administrator at all (only the refused files), and their error names the destination that refused the file instead of the source.
- File attributes (Ctrl+A) on Linux and macOS: a permission change the system refuses (a file of another user: "Operation not permitted") is retried as administrator like a rename or a delete: offered in the *Privilege Elevation* dialog, or done at once with *Request administrator rights: For modification* on. Before, it only failed.
- Administrator mode (sudo): when `sudo` does not grant the rights (no password typed before its prompt timed out, a wrong password, `Ctrl+C`), the error now says that nothing was done and why, after the name of the operation (*MkDir failed: nothing was done: sudo did not grant administrator rights…*); an operation that did run as administrator and failed says so with its reason, and one whose helper ended without a result warns that it may be partly done. Before, a refusal and a failure got the same vague message.
- Menus and dialogs: an `&` that is part of a text is shown as written, so the Settings tab reads *Language & Plugins*, and the hotkey marker no longer shows in *Edit user menu* (F2) or in the drive selector title (*Select Drive (Left)*).
- Files › Redo and its confirmation name the operation that will be done again (*Redo: Send to trash «a.txt»*), not the undo it reverses (*Restore from trash*).
- Settings › System: *Use Windows registered types* is shown only on Windows, where it has an effect, and the dialog no longer shows the "* Unimplemented/Future feature" legend, which no setting used.
- Settings › Interface › *View keymap issues…*: the window is titled *Keymap issues* (it said *File Information*), and a key that comes from a layer the preset builds on names the chosen preset: `preset 'neovim' (its 'vi' layer)` instead of `preset 'vi'`, which is not a preset you can pick.
- Keyboard shortcuts (keymap editor): the result of `F3` (*Bound to F6*) is shown once instead of twice, and giving a row other keys while the `F3` filter is on keeps that row listed (the filter is dropped) instead of leaving "Nothing matches." with no tabs and no help until `Esc`. Lists that match nothing (here and in other list windows) keep their filter line, tabs and help.
- One-line prompts (quick filter, tab title, file mask...) grow to fit their text, so the Spanish texts are no longer cut ("…vacío para"). In the Copy and Move dialogs a long filter mask is shortened inside its brackets, so the closing `]` of *Use filter [*.bak]* always shows.
- Compare files: the summary says "1 line added" (and in Spanish "1 línea añadida, 1 eliminada") instead of "1 lines added".
- Sizes use the same binary units everywhere: the panels, their totals, Ctrl+L, disk usage, duplicates and Compare files now say KiB, MiB and GiB like the viewer and the transfers did (they said KB and MB for the same 1024-based values). Ctrl+L shows one size line instead of separate KB and MB lines, and its total reads "48 B" instead of "0.00 MB".
- Panel title: in a narrow panel a long Git branch name is shortened ("[git: feature/a-ve…]") so the view mode badge after it is no longer cut off.
- Plugin Manager › Developer Tools: messages are all in the chosen language (a failed package read "✗ Failed:" followed by a Spanish text, and two errors were always in English), option 0 has a shorter label that no longer runs past the list ("0. Plugin activo: …"), a row that is still too wide ends in "…", and `↓`/`↑` stop on the dimmed *Initialize new plugin* row instead of jumping over it, so the cursor is where the keys suggest and Enter does not run the next tool by surprise.
- Copy and move (F5, F6): an error at the destination names the destination instead of the source: a destination below a file ("Not a directory"), a full or read-only disk, a folder where the file goes... The failed files of the transfer panel are listed by that path too.
- Dialogs that have the keys are always the ones on top. The expanded transfer panel (Ctrl+T) no longer covers a dialog opened over it (the password or passphrase prompt of a remote copy, an error), and when another dialog replaces it, it goes back to the progress bar instead of being painted over that dialog. A Git progress popup whose operation ended while another dialog was over it no longer stays behind taking the keys, and `Esc` closes one whose operation is over.
- SSH key passphrase and password prompts are as tall as their text and wrap a long key path instead of cutting it at the border, and the "Connecting..." note under the prompt (with its "Information" title) no longer shows around it.
- Context menu (Shift+F10): the box is as big as its entries instead of half the panel wide and most of it high.
- Terminals without the kitty keyboard protocol: `Shift+F3`, `Ctrl+F3` and `Alt+F3` now arrive on Linux and macOS (those terminals send them like a cursor position report, which was dropped), and the folder shortcuts also answer to `Ctrl+Alt+H` then the digit, since those terminals send `Ctrl+Alt+1`…`9` as `Alt+1`…`9`.
- Copy conflict dialog: the `r` answer is labelled *Rename copy* (it said *Rename both*): it gives the incoming file a free name such as `same (1).txt` and leaves the file already there as it is.
- 7z archives: a 7z error is described in words (for example "it is not a 7z archive (its first bytes are not the 7z signature)", "the archive is encrypted and needs a password", "the archive is damaged (a checksum does not match)") instead of an internal code such as `BadSignature([45, 173, …])`.
- Hex viewer: `End` shows a full last screen instead of only the last row, and paging down stops there. The status line shows the range of bytes on screen (*Offset 0x40–0x7F of 300*), and in text mode the line the cursor is on.
- Terminal screens: a command stopped with *Kill* is titled "(killed)" instead of "(failed)", and in the output of a job that is not a full terminal (a transfer) long lines wrap instead of being cut at the right edge.
- Plugins: Lua errors (in `app.log`) name the plugin file and line where they happened, such as `demo/main.lua:12:` or `demo/lib/util.lua:3:` for a module loaded with `require`, instead of a location in Pairee's own source code (`src/plugin/loader.rs:159:16`).
- Plugins: a notification sent with level `"error"` or `"warn"` (`pairee.notify`, `pairee.app.notify`) shows in Pairee's error or warning box, with its title and colors, instead of always as *Information*. Plugin install and update failures in the Plugin Manager show as errors too.
- Plugin Manager: a plugin copied into the plugins folder by hand (as the plugin guide's "Testing your plugin locally" says) now shows in *Installed plugins*, marked `[M]`, so it can be trusted, enabled, disabled and uninstalled there. It still loads untrusted until you trust it, and stays out of `plugins.lock` (it has no registry source, so it is not pinned or updated; `p` and `u` explain this). `pairee plugin list` lists such plugins too. Uninstalling a plugin folder that is a link removes only the link.
- SFTP panels: a broken symbolic link is shown with `!` in the error color, as on the local disk, instead of as a link to a file (`@`).
- `Enter` and `F3` on a broken symbolic link (local or SFTP) say it is broken in an error box instead of opening the viewer with the read error as its only line, and SFTP error messages no longer include libssh2's internal codes such as `[SFTP(2)]`.
- Help: the remote connections guide gives the key that opens the connection dialog in every preset, `Ctrl+Alt+R` (`<leader>ss` in Neovim), instead of `Ctrl+Shift+S`, which no preset binds, and finds it in the **Left** / **Right** menu, not **Files**.
- Transfer panel (`Ctrl+T`) › *File List*: each file of a finished job is listed once; the last file of a job was often listed twice.
- Copy and move (F5, F6) between the local disk and SFTP: symbolic links are recreated as links with the same target (links to folders and broken links included) when *With symlinks* is *Copy link*, both ways, and a move removes the source link. Before, links to folders and broken links were always skipped, and the job still ended as a success. A job that leaves out anything you did not ask to skip (links on FTP, WebDAV and S3, archive entries that cannot be extracted) now ends with a warning naming how many and the first, and its log no longer says it completed successfully.
- Plugins: a notification (`pairee.notify`, `pairee.app.notify`, and the Plugin Manager's install and update notices) and a plugin's `pairee.input`, `pairee.confirm` and `pairee.which` dialogs open over the dialogs already open instead of closing them. Closing them gives back what was there: a half-typed `F7`, the Plugin Manager (it no longer has to be reopened after each install or update) or the Quick View with a plugin's widget.
- Plugin Manager (`F11`): the key help at the bottom wraps onto more lines instead of being cut at the border, so *Update Selected*, *Update All*, *Uninstall* and *Close* show on narrower terminals too.
- Plugin Manager: `u` on a pinned plugin says to press `p` to unpin it first, instead of an update error that named a command-line command; `pairee plugin update` now names the plugin in its `pairee plugin unpin` hint instead of `<name>`.
- Plugin Developer Tools: *Install Local* works with the default development folder. That folder was the plugins folder itself, so a new plugin was already its own installed copy and installing it always failed; it is now `plugins-dev` beside the plugins folder (on every system), and a configuration still saved with the old folder moves to it, keeping the active plugin selected. Installing from inside the plugins folder explains which setting to change.
- Plugin Developer Tools: *Package* (and `pairee developer package`) changes only the plugin's own entry in the registry's `index.toml`. It used to rewrite the whole file, dropping `schema_version` and `generated_at`, spreading the language lists over several lines and shuffling the plugins into a different order on every run.
- Plugin Developer Tools › *Submit*: the GitHub token is shown as `*` while it is typed, like other passwords, instead of in clear text, and `Esc` drops it instead of leaving it in the Search tab's query field.
- Plugin Developer Tools › *Submit* (and `pairee developer submit`): a submission always goes through a new branch, `plugin/<name>-<version>`, and a pull request against `plugin-registry`. For the owner of `FittyAr/Pairee` (or an account that may push to it) the automatic submit would have pushed straight to the official `plugin-registry` branch, where it would be signed without review; it now creates an unused branch in that repository and opens the pull request from it. Others still push to their fork, now to that branch instead of the fork's `plugin-registry`. Pushing to `plugin-registry`, `master` or `main` is refused, and the manual instructions (without a token) push a new branch and also work for the repository's owner.
- Plugin Manager › *Search Registry*: `Esc` out of the search field keeps the plugin that was selected (in the full list it shows again), so `i` installs that plugin; before, the selection went back to the first row and `i` installed another one.
- Plugin Manager: a plugin installed or updated from *Search Registry* or *Installed plugins* shows in *Installed plugins* as soon as the job finishes, so it can be trusted right away, and going back to that tab reads the list again; before, the list stayed as it was when the manager opened until it was closed and opened again.
- Plugin Developer Tools: *Package* no longer fails with "reference 'refs/remotes/origin/plugin-registry' not found" when Pairee runs from a checkout of its repository that has fetched `plugin-registry` but never checked it out; the registry is then cloned from GitHub, and a failed clone leaves no empty folder behind.
- Plugin Developer Tools: *Package* (and `pairee developer package`) publishes the plugin's own `manifest.toml` text, changing only `license` (when it has to be set or differs) and the `[files]` checksums. It used to rewrite the whole manifest, dropping its comments, sorting its keys, spreading lists over several lines and turning inline tables such as `settings_schema` entries into subtables.
- Plugin Developer Tools: the descriptions of *Initialize*, *Package* and *Submit* (and the *Submit* row of the features help) describe what they do now: a new plugin goes into the development folder (`plugins-dev` by default), packaging copies into the local registry clone without signing or zipping anything, and submitting opens a pull request from a new `plugin/<name>-<version>` branch, of `FittyAr/Pairee` when the account may push there or else of its fork, never pushing to `plugin-registry`, `master` or `main`; they said the plugin went "directly to the official registry index" through a fork.
- Plugins: a Lua error in a plugin (a hook, a command, a preview, or `main.lua` while loading) shows in an error box naming the plugin and the first line of the error (`qahola/main.lua:27: …`), instead of only in `app.log`. A plugin gets at most one box every 10 seconds and the same message is not repeated for 5 minutes; an error the plugin has just reported itself with `pairee.notify` (level `error` or `warn`) gets none.
- Quick View (`Ctrl+Q`): a notification or dialog over it (a plugin's notice such as disk-usage's "report ready", an error) no longer brings back the file list in the quick view panel behind it; the quick view stays drawn there, and a preview that finishes loading meanwhile shows in it.

---

## [v0.14.0] - 2026-12-06

### Added

- Optional diagnostics, off unless you turn them on: the first start asks once (preselected and Esc: send nothing), and Settings → System → Diagnostics has both switches. Error reports send, for a crash, the panic message with paths, file and host names, quoted text and the user name removed plus the source line, and for an internal error only the source line; the anonymous daily ping sends version, system kind, install method, language, keymap preset, Linux distribution and terminal program, with no identifier. Reports wait as readable JSON in the data folder (`telemetry/pending`). `DO_NOT_TRACK=1` or `PAIREE_NO_TELEMETRY=1` turns it all off. See `docs/PRIVACY.md`.

### Fixed

- SFTP: a Key Path that is not a key file (a folder, or the server folder typed in the wrong field) says what Key Path is for: a private key file on this computer, left empty to log in with the password, with the server folder going in Folder. It used to say only that the file did not exist.

---

## [v0.13.0] - 2026-11-22

### Added

- Viewer (F3): text can be selected and copied without opening the editor. Text mode has a cursor line: the arrows, PageUp / PageDown and Home / End move it (the view follows) and a click puts it on a line. Shift with those keys selects whole lines from the cursor, Shift+click selects up to the clicked line, Ctrl+A selects everything and dragging the mouse selects the lines it crosses (scrolling past the edges). Ctrl+C (or Ctrl+Insert) copies the selection, or the cursor line when nothing is selected, up to 32 MB. Esc drops the selection first. The copy also goes to the editor's own clipboard, so it pastes inside Pairee where there is no system clipboard.
- SFTP: the command line of a panel showing a server runs the command on a terminal of that server, so interactive programs work (`vim`, `top`, `sudo` asking for its password), and `command &` opens a terminal screen fed by the server that can be typed into and stopped like a local one. Each command uses a session of its own, opened with the saved login (a password or key passphrase typed at the prompt is kept for it, which also lets a dropped connection reopen without asking).

### Improved

- Command line: commands run on a terminal screen inside Pairee's layout instead of taking over the whole terminal until they end. The screen is an emulated terminal (colors, cursor, full-screen programs, scrollback), locally and on SSH panels, so a `sudo su` or `vim` no longer hides the menu and the key bars. `Alt+O` brings the panels back while the program keeps running (`Ctrl+Tab` or the Screens list return to it); the bottom border says which keys do what; once it ended, `Enter` or `Esc` closes it and the panels are read again. A trailing `&` still works and does the same. Cursor position queries are answered, so programs that wait for one (PowerShell under ConPTY) draw at once.

### Changed

- Building Pairee from source needs Rust 1.99 or newer (was 1.96): file times are now set with the standard library (`std::fs::set_times`), which replaces the deprecated `filetime` crate. Dependencies updated to their latest versions (rusty-s3 0.12 among them), which also clears the new security advisories of libz-sys, url and comrak.

### Fixed

- Connection dialog: Enter on a saved connection in the list connects to it (it only loaded its fields, and Connect had to be reached by hand). A failed save shows its error over the dialog instead of closing it.
- Screens list (F12): the box is as wide as its key hint and tall enough for it, so the hint is no longer cut and the screens show.

- SFTP: a connection that fails (an unknown host, a wrong password) shows its error over the connection dialog instead of closing it, so the wrong field can be fixed and tried again; a missing field does the same.
- SFTP: the command line of a panel showing a server runs the command on that server, in the panel's folder (it used to run on the local machine, in a folder that does not exist there, and fail without a word). Panels that have no shell (FTP, WebDAV, S3, inside an archive) say so. A local command that cannot start or exits with an error now says so too.
- Windows: paths on a server read with `/` throughout (`/home/deck/umbral`, not `/home\deck\umbral`) in the panel title, the command line prompt, the info dialog, the viewer, the editor, file compare and the transfer dialogs.
- Linux installer: making `sudo pairee` work is now the default answer (`[Y/n]`); it used to be "no", which left `sudo pairee`, and `pairee` in a root shell opened with `sudo su`, as "command not found". When it is not set up, the summary says how to add it later (`--sudo-command`).

---

## [v0.12.0] - 2026-10-27

### Added

- Microsoft Store: the package registers the `pairee` command, so the Store installation starts from any terminal, and declares English and Spanish in their regional variants (en-GB, en-AU, en-CA, en-IN, es-MX, es-AR, es-CO, es-CL, es-US) for the Store listings.
- Microsoft Store: every release is now submitted to the Store automatically, both architectures in one bundle with the "What's new" text of each language, so the Store version no longer falls behind GitHub and WinGet.

### Improved

- Connection dialog: the SFTP protocol reads "SFTP (SSH)", so connecting over SSH is easy to find.
- Archives: RAR, ISO, CAB, WIM, ARJ, LZH, CPIO, RPM, DEB, XAR, DMG, VHD/VHDX, SquashFS, CHM, split `.001` archives and single `.gz`/`.bz2`/`.xz`/`.zst`/`.lzma` files open as folders (view, Quick View, copy out with `F5`, extract) through an installed 7-Zip, which also reads the 7z archives with codecs the built-in reader lacks (Deflate64...). Without a full 7-Zip, a message says to install it.
- Archives: **Extract** unpacks every selected archive (not only the one under the cursor) and says so when there is none; **Test** decompresses every entry instead of only listing them.

### Changed

- Pairee now uses the shared FittyAr folders on every platform. Windows: the program in `%LOCALAPPDATA%\Programs\FittyAr\Pairee` and the settings in `%APPDATA%\FittyAr\Pairee`. Linux: the program in `~/.local/lib/FittyAr/Pairee` (with the `pairee` command still in `~/.local/bin`), the settings in `~/.config/FittyAr/Pairee`, the log in `~/.cache/FittyAr/Pairee` and the plugin data in `~/.local/share/FittyAr/Pairee` (following the `XDG_*` variables). macOS: `~/Library/Application Support/FittyAr/Pairee` and `~/Library/Caches/FittyAr/Pairee`. The folders of earlier versions are moved into place on the first start, by the installers or by the next self-update; nothing is deleted.
- The official plugin registry is now signed, so Pairee refuses registry files without a valid signature from the first download (`REGISTRY_SIGNED`); before, a fresh installation only warned. The registry is re-signed weekly.
- Plugins: child processes start with no stdin by default (they used to inherit the terminal) and `Command:cwd` needs write access in Secure Mode; `Command:timeout` is new. The Secure Mode workspace is the active panel's local folder, and the plugin data folder is `plugin-data/<name>` (migrated from `<name>.pairee`).
- Release files no longer carry a second copy named with the Rust target triple (`pairee-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz` and so on): only the platform names (`pairee-X.Y.Z-linux-x64-musl.tar.gz`) remain. 0.11.0 was the last release with both, so Pairee 0.10 or older must update to 0.11.0 (or reinstall) before it can update further. The release build jobs are named by platform too.

### Fixed

- Delete: a delete the system refuses (a folder that is read-only or belongs to root, an unreadable subfolder) says how many items were left, the first refused path and why, instead of "files could not be transferred" or the trash library's debug text; a permanent local delete then offers to delete what is left with administrator rights (sudo / UAC). An item whose folder does not let it be removed is refused before anything inside it is deleted (it used to be emptied and then kept), the folders holding a refused item are no longer reported again as "Directory not empty", and a file that could not be removed keeps its permissions.
- Retry as administrator: renaming with administrator rights on Linux and macOS really runs elevated (it used to ask for the sudo password and then rename without the rights again).
- `sudo pairee` (Linux and macOS): root keeps its settings, log, session and plugin data in its own home, ignoring the `HOME` and `XDG_*` that `sudo -E` or an `env_keep` rule carry over, so it no longer writes root-owned files into the user's folders (which then broke the user's own Pairee) or loads the user's plugins. As root, plugins always run in Secure Mode and a self-update is refused unless root owns the program.
- Linux installer: `sudo pairee` works for a user installation. sudo's `secure_path` leaves `~/.local/bin` out, so the installer offers a root-owned copy in `/usr/local/lib/FittyAr/Pairee` linked from `/usr/local/bin/pairee` (`--sudo-command` makes it without asking); later installs refresh it and `uninstall` removes it.
- SFTP: servers whose `known_hosts` entry holds only some of their host keys (typically just the Ed25519 one that OpenSSH picked) no longer fail with a false "host key does NOT match" warning. Pairee now asks the server for a key type already in `known_hosts`, as OpenSSH does, instead of libssh2's own order (ECDSA first). When the server's key is of a type `known_hosts` lacks, the message says which key to add instead of warning of an attack.
- SFTP and Git over SSH on Windows: Ed25519 and ECDSA host keys and the modern key exchanges (curve25519) work. libssh2 is now built on OpenSSL on Windows too; its Windows backend only knew RSA keys, so a server listed in `known_hosts` by its Ed25519 key was refused.
- Error and info messages show their whole text, word-wrapped in a box that grows with it; long messages (a refused SSH host key, for one) used to be cut at the box's edge.
- Linux installer: `pairee` starts from any new terminal right after `install.sh`, without exporting `PATH` by hand. The installer adds `~/.local/bin` to the `PATH` in the startup files of bash, zsh, fish, ksh and tcsh (on Ubuntu the folder was only picked up at the next login), links `/usr/local/bin/pairee` when run as root, and `uninstall` undoes both.
- Archives: copying out of a 7z (`F5`) or viewing one of its files failed with a checksum error when other entries of the same solid block were passed over.
- Archives: RAR and ISO extraction failed with the 7-Zip Pairee downloads (it cannot read them); an installed 7-Zip is now used first.
- Archives: copying out of an archive and **Extract** follow the conflict setting (overwrite, skip, rename, ask) instead of silently skipping files that already exist.
- Transfers: a job that fails, or ends with files that could not be copied, shows why; before, the minimized transfer bar vanished without a word.
- Transfers: Paste treats the panel folder as the destination, like `F5`: a folder pasted into a folder of the same name nests instead of merging into it (and, after Cut, deleting the source).
- Transfers: **Retry failed** retries each failed file where it was going (keeping its folders) instead of flat in the destination, and remote or archive jobs keep their connection.
- Transfers: starting a queued job (`P`) no longer pauses the running one, which stalled the whole queue, and really moves it ahead of the other queued jobs.
- Copy/Move dialog: it starts from the transfer settings (conflict mode, links, attributes) instead of overriding them; "Rename" can be chosen, and the choices are labelled by what they do ("Overwrite older" read "Append", "Copy link" and "Copy target" were swapped).
- Archives: one item copied out of or into an archive under a name typed in the dialog gets that name instead of a new folder of that name; a renamed copy never takes the name of another extracted file; copies between an archive and a remote panel are refused up front instead of failing file by file.
- Archives: the Copy/Move dialog's filter applies when copying into or out of an archive; `F6` of a folder into a zip with `*.txt` used to pack every file and then delete them all from disk, and now packs and deletes only the matching ones (a filtered move out of an archive likewise removes only what it extracted).
- Transfers: `F6` of a file onto itself (both panels on one folder, name kept) is skipped as "already there" instead of asking to overwrite the file with itself and then failing.
- Transfers: progress totals match the work: moves done as instant renames no longer read "3/0", extracting a few entries counts those entries instead of the whole archive (1 file read 1/5000), and the low-disk-space warning is a log line instead of a skipped file.
- Archives: archive jobs report real paths (the archive file and the folder written to), so the automatic transfer report is saved next to the extracted files instead of in Pairee's working folder, and the "eject" post-action finds the drive.

- Updater: a copy installed from the Microsoft Store is recognized (`WindowsApps` folder) and points to the Store for updates instead of trying to replace itself in a read-only folder.

- Plugins: Secure Mode no longer lets `Command:cwd` or `tar`/`git`/`zip` path arguments write into the config or other plugins; uninstalling clears the plugin's trust and data; an unreachable blocklist or a corrupt `plugins.lock` is an error instead of being ignored; installs and `install_local` are staged and swapped atomically; reloads cannot register a stale plugin; `developer package` no longer rewrites the source manifest.
- Transfers and remotes: 7z extraction no longer hangs on stderr output, FTP/S3 paths with spaces or accents and WebDAV absolute links open correctly, SFTP write errors are reported, copying a folder into a same-named panel folder nests, `descript.ion` handles names with quotes, archive entries with Windows-invalid names are refused, and the admin listing asks for the sudo password.
- Git: Enter on a stash applies it (`p` pops), renames show as renames, `abort_merge` needs a pending operation, and discarding a dangling symlink works.
- Updater and installers: the download has an idle timeout instead of 120 s total, a second update on Linux no longer writes `pairee (deleted)`, and the installers clear old settings only after the download is verified.
- Updater: on macOS, a `pairee` started through a symlink updates the program behind the link instead of replacing the link with a copy.
- Interface: dragging files onto the command line quotes paths correctly on Windows, the history keys no longer erase the line, renaming rejects paths, credential prompts no longer steal typed keys, `cd a && b` goes to the shell, and the info panel and several messages are translated.

---

## [v0.11.0] - 2026-10-14

### Added
- Theme files have a `[ui]` table of semantic colors (accent, warning, danger, error, success, muted, ...) used by dialogs, the transfer panel, status labels and progress bars; they are also the `ui_*` entries of "Color groups". Themes without it keep today's colors.
- Duplicate finder: "Follow symbolic links" option (files below linked folders are searched; a file reached twice counts once and loops are skipped).
- Plugin API 1.3.0: positional widgets (`ui.Rect`, `Pad`, `Pos`, `Bar`, `Clear`, `Fill`, `widget:area(rect)`, `Layout:split(rect)`, lists of widgets from `peek`), `pairee.cx.tabs` / `tasks` / `yanked` and panel URLs, `File` inherits the fields of `Cha`, and `pairee.fs` on remote URLs of connections open in a panel (trusted plugins; read-only in Secure Mode).
- `pairee --help` (`-h`) lists the options and subcommands, and `pairee plugin|developer|keymap --help` the commands of each, in the configured language.
- Linux and macOS: "Copy attributes" in the Copy / Move dialog also copies extended attributes, and "Copy access control list" copies POSIX ACLs (Linux) and extended ACLs (macOS).
- Interrupted copies to and from SSH servers resume from the part already written, like local ones.
- Tar (plain, .gz, .bz2, .xz) and 7z archives can be changed like zip ones: copy files into them, create folders, edit and delete entries. Files and folders can also be moved into and out of zip, tar and 7z archives.
- `install.sh` installs the aarch64 build on 64-bit ARM Linux, and `install.ps1` the ARM64 build on ARM64 Windows.
- Git: fetch, pull and push now work with SSH remotes (`git@...`), using ssh-agent or your default keys in `~/.ssh`.
- Plugins can be enabled or disabled in the Plugin Manager (`e`); disabled plugins are not loaded.
- Secure Mode can be toggled in the Plugin Manager (`s`); trust, enable and Secure Mode changes apply at once by reloading the plugins.
- Secure Mode can also be switched in the configuration dialog (Plugins tab); OK applies it at once, like the Plugin Manager.
- Plugin settings can be edited in the Plugin Manager (`c` or Enter): a form with a checkbox or field per setting, checked against its type, applied at once.
- Plugin previews in the Quick View can show images, styled text, lists, tables, gauges and split layouts; plugins can prepare previews ahead of time and scroll them with PgUp / PgDn.
- Plugin API 1.2.0: clipboard, persistent plugin state, path / URL / file-information values, image helpers, theme and runtime information (see `docs/api/lua/v1.md`).
- Setting "Overwritten files go to the Recycle Bin" (System tab, `transfer_trash_replaced`, on by default) decides whether a file replaced by a copy or move is sent to the trash first.
- SSH preset passwords are stored in the system keyring; passwords found in `config.toml` are moved there automatically.
- Plugin registry files are checked against minisign signatures made with the Pairee key pinned in the binary. Once Pairee has seen the registry signed, unsigned registry files are refused (`[security] registry_require_signature`, on by default; until then they only show a warning).
- A signed plugin registry index (and blocklist) carries a serial and a signing date: Pairee refuses one older than the last it accepted (an old index replayed by a mirror) or signed more than 30 days ago (a frozen mirror). The limit is `registry_max_age_days` under `[security]` in `config.toml` (`0` turns it off). Maintainers sign the registry with `cargo xtask sign-registry`.
- The Copy / Move dialog options now work: "Copy files access mode" keeps permissions (Unix) or the access control list (Windows), "Produce sparse files" leaves runs of zeros as holes, "Use copy on write" clones the data instantly where the file system supports it (Btrfs, XFS, APFS, ReFS) and copies normally elsewhere, and "Process multiple destinations" copies to every `;`-separated destination (a move copies to all and moves to the last).
- "Process multiple names" in the Make folder dialog creates every `;`-separated name.
- Copies resume where they stopped: a copy interrupted by a crash, a power cut or a failed attempt continues from the part already written (after checking it matches the source).
- When a copy overwrites a file, the old file goes to the trash, so undoing the copy brings it back.

- Terminal screens of `command &` can be closed (F10, the close box or Delete in the screens list), their process stopped (F8), scrolled back (Shift+arrows, Shift+PageUp/PageDown, mouse wheel) and typed into.
- Setting "Lines kept per terminal screen" (System tab) bounds the output a terminal screen keeps.
- Command line editing: cursor keys, Home/End, Delete, Ctrl+W to delete a word and Tab to complete file and folder names.
- A terminal smaller than 24×8 shows a "terminal too small" notice instead of a squeezed layout.
- The viewer's key bar shows the encoding key (F8).
- Help page with the keys of the Vi layer shared by the Neovim and yazi presets.
- Editor: find and replace dialog (`Ctrl+F7` / `Ctrl+H`; find stays on `F7` / `Ctrl+F`) with case sensitive, whole words, regular expression (`$1` groups in the replacement), backward and wrap-around options. Replace goes match by match and "All" replaces every match as one undo step; `Alt+F7` / `Shift+F3` search backward. Matches on screen are highlighted, and patterns and replacements are kept in the history (`Ctrl+Up` / `Ctrl+Down` in the dialog).
- Syntax highlighting in the editor and the viewer, in new `[syntax]` theme colors, for 29 languages (Rust, C, C++, C#, Go, Java, Kotlin, Swift, JavaScript, TypeScript, Python, Ruby, PHP, Lua, shell, PowerShell, batch, HTML, CSS, XML, JSON, YAML, TOML, INI, Markdown, SQL, Makefile, Dockerfile, diff). Settings "Syntax highlighting" and "Highlight files up to" (Editor tab, 2 MiB by default) apply at once to open editors and viewers, and "Save as" with another extension switches the language. Languages are TOML files of regular expressions: put your own in the `syntax` folder of the configuration directory to add languages or replace built-in ones (see the help, "Syntax highlighting definitions").
- Syntax highlighting understands nested languages and matching delimiters: HTML highlights `<script>` as JavaScript and `<style>` as CSS, PHP files are HTML with PHP inside, and Markdown code blocks use the language of their info string; heredocs (shell, PHP, Ruby), Rust raw strings, Lua long brackets and C++ raw strings end at their own delimiter; JavaScript, TypeScript and Ruby regular expressions are told apart from divisions. Definition files can do the same (`${1}` in `end`, `after`, `include`, `host`).
- Your syntax definitions are reloaded when a file in the `syntax` folder changes, or with "Reload syntax highlighting definitions" (command palette); open editors and viewers are highlighted again, and a file with errors is reported and keeps its previous version.
- Branch view (`Ctrl+Alt+X`, `Ctrl+Shift+B` in the Standard preset, Commands menu): every file below the current folder in one flat list with its relative path, read in the background; sorting, filters, selection and file operations work on it, and the action again (or leaving the folder) returns to the normal listing.
- Jump to a frequent folder (`Ctrl+Alt+Z`, `z` in the yazi preset, Commands menu): visited folders ranked by frecency as zoxide does, with a fuzzy filter. `z <words>` on the command line jumps straight to the best match. The ranking is saved in `frecency.toml` only while "Save folders history" is on.
- Compare files (`Ctrl+Alt+C`, Commands menu): a unified or side-by-side diff of the two selected files (or the cursor file of each panel) outside Git; binary files show whether they are identical, with their hashes.
- Duplicate finder (`Ctrl+Alt+U`, Commands menu): searches the selection or the current folder (smallest size and hash algorithm to choose), groups the duplicates with their sizes and wasted space, marks every copy but the newest, oldest or first, deletes or trashes the marked files and shows a file in the panel.

- Connection manager (`Ctrl+Alt+R`, Left / Right → Connect to server...): save, edit, delete and connect SFTP, FTP, FTPS, WebDAV (HTTP / HTTPS) and S3 connections and open them in either panel. Copy and move work between any two places: local ↔ remote and remote ↔ remote (e.g. FTP → S3), with the transfer panel's progress, conflicts, retries and verification.
- Pairee asks for a missing password or key passphrase in a prompt while connecting, instead of failing: SFTP logins, encrypted SSH keys (also for Git fetch, pull and push), and FTP / WebDAV / S3 connections without a stored password or whose password was rejected. Esc cancels.
- FTP: file information comes from `MLST` when the server supports it (one request instead of listing the whole folder).
- FTPS and WebDAV over HTTPS work with self-signed and private-authority certificates: Pairee shows the SHA-256 fingerprint of a certificate the system does not trust and, when you accept it, remembers it for that server; the TLS options of a connection can also name a trusted PEM file (`ca=`) or turn checks off (`insecure=true`, with a warning on every connection).

### Improved
- The frequent-folder list leaves out (and forgets) local folders that no longer exist when it opens, not only when one is chosen.
- The branch view is kept in the session (a restored tab shows it again) and refreshes itself when files change in any subfolder (watched natively, or polled on network folders and SFTP).
- When a plugin copies text of several lines to the clipboard, Pairee says so ("Plugin X copied N lines to the clipboard"), so a command hidden on a later line does not get pasted unnoticed.
- Plugins in Secure Mode can no longer use arguments of an allowed tool to run other programs (`git -c core.sshCommand=…`, `--upload-pack`, `tar --to-command`, `fd --exec`, `rg --pre`, `fzf --preview`, ...); `sed` and editors can no longer be declared.
- Plugins: `pairee.ps.sub` callbacks get who sent each event (`meta.sender`, `meta.trusted`, `meta.from_host`), set by Pairee, and untrusted plugins can no longer publish under Pairee's own event names (`on_cd`, `on_key`, ... and `pairee.*`).
- Git: a pull whose merge conflicts no longer gives up: like `git pull`, it leaves the merge in progress with conflict markers in the files, lists them, and the Git panel title shows "MERGING (N conflicts)"; stage each resolved file with Space and commit, or abort with `X` (also for cherry-picks and reverts).
- Git: merges, cherry-picks and reverts without conflicts are committed at once, like the Git command line (default merge message, original message and author for cherry-picks, "Revert ..." for reverts).
- Git: passphrase prompts of fetch, pull, push and clone go to the window that started them (the same per-state prompt connections use) instead of a process-wide one.
- Git errors that were still in English (no working directory, unsupported merge, branch not found, rebase failures, no remote) are translated.
- A viewer still opening a file applies highlighting settings changed in the meantime once the file is loaded.
- A dialog opened from another one now shows over it instead of hiding it: the file mask and folder tree of the Copy / Move dialog, the Git prompts (commit, checkout, diff, branch and tag names, confirmations, remotes) over the Git panel, and the development plugin picker over the Plugin Manager. Closing it returns to the dialog underneath.
- The screens list (F12) opened over dialogs brings all of them back when closed, not only the top one.
- The color groups and file highlighting dialogs open over the configuration dialog instead of replacing it, and what they save is no longer undone by pressing OK in the configuration dialog.
- The Git diff view can show the changes side by side (`Tab`).
- Git text prompts (commit message, branch / tag / stash names, add remote, clone) accept pasted text, and keys of the `[list]` keymap no longer turn typed letters into list moves there.
- Files added to a zip, tar or 7z archive keep their permissions and modification time, and extracting zip and 7z archives restores the stored Unix permissions.
- Moving files or folders within one drive is instant: they are renamed instead of copied and deleted. Moves to another drive, moves with "Verify after copy" and filtered moves still copy.
- Copies and moves to and from SSH servers now ask (or follow the setting) when a file exists, retry failed files, verify copies, keep times and permissions, and write each file under a temporary name first.
- Direct I/O ("Disable write cache") now bypasses the cache for every whole block of a file, not only for files whose size is a multiple of 4 KiB.
- Queued transfers start at once instead of after a short delay, and an idle transfer engine no longer wakes up five times a second.

- Text in the plugin manager, shortcuts list, file associations and undo labels is cut by display width, so wide characters stay aligned.
- Theme colors and highlighting rules are prepared once when they change instead of on every frame.
- Pictures in the quick view, plugin previews and the viewer are resized once per size instead of on every redraw.

### Changed

- `install.sh` no longer stops when `minisign` is missing: like `install.ps1`, it downloads the official minisign build (version and SHA-256 pinned) into its temporary folder and verifies the release with it, so `curl ... | sh` works on a clean system.
- Connection passwords in the system keyring are now stored per connection (by a unique id written to `config.toml`) instead of by name: two connections with the same name keep their own password and a rename keeps it. Existing entries are moved automatically.
- Neovim and yazi presets: "Show / hide key bar" is `Ctrl+Alt+N` and "Path to command line" `Ctrl+Alt+J` (their Norton keys are used for paging there); yazi: "Swap panels" is `Ctrl+Alt+Y`.
- Renamed files are colored in the panels as in the Git panel.
- Sizes in dialogs, the transfer panel and the viewer status line use binary units (KiB, MiB, GiB), matching the 1024-byte steps they are computed with.
- The log file `app.log` is appended to instead of truncated on every start, and rotates to `app.log.1` past 5 MiB; two Pairee windows no longer overwrite each other's log.
- Release builds log at `info` level instead of `debug` (`RUST_LOG=debug` restores the detail); errors while loading the configuration or running a subcommand are now logged too.
- `install.ps1` always verifies the release signature, with the official minisign build it downloads itself (pinned version and SHA-256); `-InsecureSkipSignature` accepts the download on its SHA-256 checksum alone. Both install scripts can also just download and verify (`--verify-only` / `-VerifyOnly`).
- Release archives are named after the platform instead of the Rust target triple: `pairee-X.Y.Z-linux-x64-musl.tar.gz`, `pairee-X.Y.Z-macos-arm64.tar.gz`, `pairee-X.Y.Z-windows-x64.zip`... 0.11.0 is the last release that also publishes each archive under its old name, so Pairee 0.10 and older can still update itself to it.
- Git: pull follows the branch's configured upstream instead of always using the same-named remote branch.
- Git: aborting a merge keeps the local changes you had in other files, like `git merge --abort`.
- Untrusted plugins can only fire navigation, view, sort, selection and help actions (and their own commands) with `pairee.emit`.
- In Secure Mode plugins can no longer write to Pairee's config folder, and commands they run only get locale, terminal and colour variables from them.
- Plugin `min_pairee` versions are read as semver (pre-releases accepted); an unreadable version stops the plugin from loading.
- Plugin settings are converted with the type declared in `settings_schema`.
- "Verify after copy" reads every copy back from the disk and compares it with the source; a file that does not match is retried and, if it still differs, reported as failed. Files copied without verification are no longer marked as verified in the job log.
- Terminal screens (`command &`) and apply-command run on Pairee's own pseudo-terminal layer (ConPTY on Windows, `posix_openpt` on Unix) instead of `portable-pty`, which also drops the unmaintained `serial` crate (RUSTSEC-2017-0008) and a second copy of `nix`, `bitflags`, `thiserror` and `winreg`. A terminal screen's process now sees the size of Pairee's window and is told when it changes.
- `cargo deny` now fails on duplicate versions of shipped crates; the few that only an upstream release can remove are listed in `deny.toml` with the condition to drop them.

- The screens list and the command-line screen indicator are translated.
- The transfer panel (conflict dialog, jobs list, tabs, options, statistics), the yazi sort and view key boards and the development plugin picker are translated.
- yazi preset: `z` jumps to a frequent folder (as zoxide in yazi); finding files stays on `s` / `S`.
- Keymap problem reports are translated; unused translation keys were removed and a few Spanish texts translated.

- SSH presets became connections of any protocol: `[[ssh_presets]]` in `config.toml` is read as SFTP connections and written back as `[[connections]]`; their keyring entries move from `ssh-preset:<name>` to `connection:<name>`. `[security] ssh_passwords_in_config` is now `passwords_in_config` (the old name still works). Saved sessions with SSH tabs still reopen.
- Building Pairee from source needs Rust 1.96 or newer (was 1.93), the version the latest dependencies require.

### Removed
- `run.bat` and `run.sh`: their developer menu is now `cargo xtask dev` (also `cargo xtask dev <action>`, e.g. `cargo xtask dev clippy`).

### Fixed
- Copying a folder into itself or a file onto itself showed the untranslated message key instead of the error; the help index shows translated titles for every page (it showed file names such as "Ssh Sftp").
- Files written into a zip, tar or 7z archive from a remote panel or another archive are staged in a private temporary file instead of being held whole in memory, so large files no longer risk running out of memory; the temporary file is removed when the copy ends, fails or is cancelled.
- Errors from archives and extraction (unsafe entries, decompression bombs, links in the way, 7z failures, unsupported formats) and from creating folders and links, reading folders, changing attributes, wiping and saving descriptions are shown in the configured language, and name the file and the cause.
- SSH: a wrong passphrase for an encrypted key is asked again (up to three times, saying the previous one was wrong) instead of failing the connection.
- Passwords and passphrases typed into prompts or read from the keyring are wiped from memory when no longer needed.
- Keys: `Ctrl+,` (a literal comma) works in keymaps, overrides and plugin key declarations instead of being split at the comma.
- Keymap load messages (unknown actions, invalid or duplicate chords, unreadable presets) are translated.
- Command line: `--version` / `-V` works after other options (`pairee --no-mouse --version`); `--standalone` opens the new window only after the other arguments are checked, and neither it nor the internal `--elevated-helper` is recognized after `--`.
- Syntax highlighting: an `after` pattern using `^` keeps matching far into a long line; language names compare the same way everywhere (any case, including non-ASCII); the viewer picks the language again after changing the encoding.
- Remote branches of remotes whose name contains `/` (`team/eu/main`) are split correctly when checking out or deleting them.
- Configuration and state files are flushed to disk together with their folder on Linux and macOS, so a crash right after saving cannot bring back the old file.
- Git: a repository whose status cannot be read (for example a corrupt index) no longer looks clean: the Git panel shows the error in the Status tab, the panel header says "status unavailable", and Commit reports the error instead of "No changes".
- Git: pressing Esc while a pull, fetch or push is finishing no longer claims it was cancelled when it had already completed (a pull may have merged): the popup shows "Cancelling…" and then the real outcome. A second Esc hides the popup.
- Git: deleting a local branch that is not fully merged (into its upstream, or HEAD) now asks a second time, saying its unmerged commits will be lost, instead of deleting it straight away.
- Cancelling a "run command on each file" job stops the running command instead of waiting for it to finish.
- A command running in a terminal screen that does not read its input no longer freezes Pairee when you type into it or stop it; on Linux and macOS, stopping it (F8) hangs up the jobs it started too, and pressing F8 again kills them.
- Windows: closing the console window, logging off or shutting down saves the session and restores the terminal before Pairee ends (it was killed at once); Ctrl+Break quits cleanly like Ctrl+C.
- Linux and macOS: a second termination signal is handled too, and resizing the terminal no longer repaints twice. Linux: reading the held modifier keys from X11 no longer reconnects to the display every 50 ms.
- Two Pairee windows open at once no longer undo each other's saved settings, keybindings, history and folder frecency: each saves only what it changed, on top of what the other saved (under a file lock). The session is written whole by the last one to quit.
- `install.ps1 -Uninstall` run through `irm | iex` no longer closes the PowerShell window, and installing or uninstalling no longer rewrites user `PATH` entries such as `%USERPROFILE%\bin` as fixed paths; uninstall removes every copy of the Pairee entry.
- The ARM64 Windows installer refuses to install on x64 Windows, where its program cannot run.
- `install.sh uninstall` also offers to remove the log and the plugins' data, not only the configuration.
- Folder sizes and the disk usage view are marked incomplete again when some entries of a folder cannot be read, and copies report such folders instead of silently leaving those entries out.
- Previews drawn with `pairee.ui` are shown in the Quick View, and plugin commands, previews and hooks can use dialogs, `pairee.sync` and other calls that wait; waiting for the user no longer counts against a plugin's 10-second limit.
- A keyring that could not be read at startup (locked, temporarily unavailable) no longer makes the next save delete the stored connection password; it is read again when connecting.
- Removing or renaming an SSH preset now deletes its old password from the system keyring.
- Starting Pairee with a plugin under development whose folder was gone deleted the saved SSH preset passwords from the system keyring.
- `pairee plugin install <name>` failed for every plugin: the name was sent to the registry with a `.pairee` suffix that plugin names cannot have.
- Git: pull and fast-forward merges no longer discard uncommitted changes; they stop with an error when your local changes would be overwritten.
- Git: committing after a merge records both parents and ends the merge; committing after a cherry-pick or revert clears its in-progress state.
- Git: a push the remote rejects is reported as an error instead of a success.
- Git: a wrong or passphrase-protected SSH key no longer makes authentication retry forever.
- Git: rebase skips commits that are already applied instead of aborting.
- Windows self-update (zip install): the new `pairee.exe` is put in place while Pairee runs, and the previous one is restored if that fails, instead of a helper script that waited 2 seconds and copied without checking errors. Restart Pairee to use the new version.
- The updater removes the files earlier updates left behind (the replaced `pairee.exe`, the downloaded installer).
- `install.sh` honours `XDG_CONFIG_HOME`, removes its temporary files when interrupted, replaces a running `pairee` without "Text file busy", and no longer cancels a non-interactive update when `/dev/tty` cannot be opened.
- The MSIX package no longer replaces the minimum Windows version it declares with the Pairee version.
- A plugin could crash Pairee by passing a sparse table such as `{[2^60] = 1}` to `pairee.emit`.
- Plugins running loops of expensive string functions were never stopped by the execution time limit.
- An unreadable `config.toml` turned Secure Mode off for plugins; plugins now run in Secure Mode until the file is fixed.
- `require` did not work in untrusted plugins.
- Plugin `cd` requests now resolve relative paths, check that the folder exists and leave SSH and archive panels alone.
- Installing, updating and linting plugins from the TUI no longer prints over the screen or waits for terminal input.
- Loading plugins no longer re-reads and may no longer rewrite `config.toml` for every plugin.
- Registry downloads are size-limited, and updating a plugin removes the files the new version no longer ships.
- The Plugin Manager update key (`u`) respects pinned plugins.
- An invalid `keybindings.toml` or theme file is backed up and kept instead of being replaced by the defaults; theme names cannot point outside the themes folder.
- Switching theme no longer overwrites the theme file with the built-in colours.
- Copying or moving a file onto itself (both panels on the same folder, "Overwrite") emptied or deleted it. It is now refused with an error.
- Overwriting a file was not safe: a cancelled or failed copy left a cut-down file and the original was lost. Copies are now written to `<name>.pairee-part`, flushed to disk and only then put in place; cancelling keeps the original.
- Copying a folder into one of its own subfolders nested copies until the path got too long. It is now refused, and loops of links are detected when links are followed.
- Copying a link changed the permissions and times of the file it pointed to; relative links became absolute (and broke when moved); and replacing a folder with a link could delete the folder. Links are now copied as they are and a folder is never replaced by a link.
- A move reported success even when the source could not be deleted (for example a read-only file on Windows); it is now reported as failed.
- Synchronizing folders with "follow links" could delete files outside the synchronized folders through a link; deletions never follow links now.
- A move with "follow links" took the files out of linked folders outside the moved tree; moves now move links as links.
- Deleting links to folders and junctions failed on Windows.
- Unreadable folders were silently left out of copies, moves, folder imports into archives and SSH transfers; they are now reported.
- A link to a folder on an SSH server no longer stops a whole copy: it is skipped with a warning.
- A broken link at the destination was followed and the copy written where it pointed; it is now replaced like any other file.
- Progress could pass 100 % when files were retried.
- The low disk space warning checked a destination folder that did not exist yet.
- Alternate data streams were copied after the read-only attribute was set, so they were lost; the "copy streams" option now controls them on its own, and long paths work for attributes, streams and permissions on Windows.
- The transfer speed kept being reported after a job ended.
- Find files with "containing text" stopped reading a file at the first byte that was not valid UTF-8, so text in Latin-1, UTF-16 or binary files was missed; files are now decoded like the viewer does (binary files are searched byte by byte), and closing the search stops it at once.
- Adding files to a zip archive changed the archive's permissions to owner-only, and entries over 4 GiB failed; compressing to zip also failed on files over 4 GiB and stopped silently at unreadable folders.

- The plugin manager no longer crashes when a registry plugin has a non-ASCII name or author.
- Plugin manager descriptions no longer freeze the app in a very narrow terminal.
- The panels now use the "Files highlighting" rules from Options instead of always the built-in ones.
- Output of a background command no longer goes to the wrong screen, or gets lost, after an earlier screen is closed.
- `cd` on the command line accepts quoted names (as drag & drop inserts them), `~/folder`, `cd -`, relative paths and SFTP or archive panels, and records the folder history.
- Typed text stays visible on the command line when the prompt is long.
- A double click in a long panel opens the entry that was clicked: the panel scrolls only when the cursor leaves the view.
- The help window no longer crashes in a very small terminal, and its texts are translated.
- Missing texts for the plugin developer install messages and the video mode hint.
- Uninstalling a plugin in the Plugin Manager (`d` / Del) asks for confirmation first.
- PgUp / PgDn in the quick view scroll to the real end of the text whatever the panel height, and a plugin preview scrolls by its own rows (images, which are scaled to fit, no longer keep a hidden scroll position).
- "Select folders" applies the same way everywhere: it decides whether masks (`+` / `-`), Select all, Invert selection, Shift+click and right-drag ranges and visual mode take folders, while Insert, Ctrl+click and a right click always toggle the entry under the cursor (see the help).
- One-line text fields in dialogs scroll sideways so the cursor stays visible on long paths, and a click in a field (scrolled or holding wide characters such as CJK) puts the cursor where it was clicked.
- A file drag starts only once the pointer moves two columns or a row from where it was pressed, so a slightly shaky click is still a click; in visual mode, clicking a row or turning the wheel extends the range like the cursor keys; "Open package folder" in the plugin developer tools finds the package of the active plugin wherever Pairee was started from.
- The folder tree (Alt+F10, and F10 in the Copy / Move dialog) and the archive commands' List and Test read in the background, so a slow disk, a network share or a big archive no longer freezes the screen; the tree no longer leaves out the first entry of each subfolder.
- Sorting by creation time, access time, owner or description now uses those fields (they used to fall back to the write time or the name); the sort modes dialog lists them, and the panel title shows C, A, O or Z. Owners are known on Linux and macOS, and descriptions come from `descript.ion`; where a field is unknown (remote panels, owners on Windows) entries keep name order.
- Transfer panel, Options tab: the speed limit, "Verify integrity" and the new "If the file exists" row now change a running job (the limit at once, the others from the next file); the options that a job only reads when it starts are marked "(set when the job started)" and no longer pretend to change it.
- Starting with a session whose folders are on an offline network share no longer freezes Pairee: those tabs open at once, their title says "Connecting…" ("Unavailable" after 10 seconds or when the share cannot be read) and they fall back to the nearest readable folder in the background; the drive menu no longer probes every drive letter (an offline mapped drive used to stall it).

---

## [v0.10.0] - 2026-10-11

### Added
- `pairee --version` (`-V`) prints the installed version.
- macOS builds (Intel and Apple silicon) on every release; the built-in updater picks them up.
- Full mouse support where the terminal reports it: panels (click, double click, Ctrl/Shift click, right click or right drag to tag, column titles sort, wheel), drag and drop of files onto the other panel, folders, tabs or the command line, a draggable border between the panels, the menu bar and its drop-downs (a hidden bar shows when pointing at the top row), the function-key bar, and every dialog control (buttons, lists, check boxes, tabs, text fields). Dialogs move by their top border and flowing ones resize by their corner. Plugins get an `on_mouse` event.
- Mouse setting `Auto` / `On` / `Off` (was on/off): `Auto` captures the mouse only where the terminal reports it. `PAIREE_MOUSE=0|1` and `--no-mouse` override it, and the `toggle_mouse_capture` action hands the mouse back to the terminal to select text.

### Changed
- Release tooling: `cargo xtask release` replaces the PowerShell and Bash bump scripts and updates every dependency to its latest compatible version before each release. Releases are built only from commits that pass every check, every package is smoke-tested, and a draft is published after approval. A pre-push hook (`cargo xtask install-hooks`) runs rustfmt and the spell check locally.

### Fixed
- With the mouse setting off, Pairee still captured the mouse, so the terminal could not select text.
- Programs started from Pairee (shell commands, file associations, `sudo`) received mouse escape sequences when the pointer moved.
- The `.deb` package declared an invalid dependency (`$default`), so dpkg and apt refused to install it.
- The Windows installer no longer asks for administrator rights: it installs for the current user, as it always did, and new terminals see the updated PATH right away.

---

## [v0.9.0] - 2026-10-09

### Keyboard

- **Presets for the program you come from.** Four keymaps keep the keys of their programs: *Norton Commander / Far* (the default), *Standard* (Windows Explorer, VS Code, Total Commander), *Neovim* (Vim, vifm, oil.nvim, nvim-tree, with a `Space` leader) and *yazi*. Each says what plain letters do: type into the command line (Far), jump to a file (Explorer) or act as commands (Vim, yazi). Key sequences (`g g`, `Ctrl+w h`), the leader key and Norton's `Alt`+letter quick search are supported. The F1 help has a reference page per preset (generated from the presets, `pairee keymap print --preset <name> --lang <code>` prints it) and a "Coming from another program" guide.
- **Keyboard shortcuts list** (`Ctrl+K` in Norton, `Ctrl+K Ctrl+S` in Standard, `g?` in Neovim, `~` in yazi, **Options → Keyboard shortcuts...** in the `F9` menu, or **Options → Configuration → Interface**): every command of the panels, editor, viewer and dialog lists with its keys, searchable by name or by pressing a key. `F2` rebinds, `Ins` adds a key, `Del` removes, `F8` restores, `Ctrl+←/→` previews another preset, `F9` saves your preset. Changes apply at once. It replaces the which-key overlay; the command palette now shows each action's key.
- **New actions** available in every preset: file clipboard (yank / cut / paste, paste overwriting, paste as link), recycle bin vs. permanent delete, select all, visual (range) selection, back / forward through visited folders, home and root folder, half-page moves, search in the panel with next / previous match, create a file or folder, rename the name only, copy name / folder path, focus a given panel, cycle view and sort, and Far's command-line keys (`Ctrl+Enter`, `Ctrl+F`, `Ctrl+E`/`Ctrl+X`, `Ctrl+Y`) and `Ctrl+P` / `Ctrl+B`.
- **Editor, viewer and dialog lists** take their keys from the preset too, and help, screens, palette and the shortcuts list work over the editor and viewer with whatever key they have.
- **Plugins** declare commands with suggested keys per preset (`[[commands]]` in `manifest.toml`); they join the keymap, the palette and the shortcuts list, never take a key the preset uses, and can be rebound. `pairee.keymap.list()` / `chord_for()` read the keymap and `pairee.emit()` runs any action.

### Changed (keyboard)

- *Norton Commander / Far* follows NC/Far again: `F7` makes a folder, `Shift+F6` renames, `Ctrl+Shift+F6` is the multi-rename tool, `F11` opens plugins, `Ctrl+\` goes to the root, and `Alt`+letter is the quick search. Pairee's own keys moved to `Ctrl+Alt`+letter: tabs `Ctrl+Alt+T`/`W`/`O`, Git `Ctrl+Alt+G`, SSH `Ctrl+Alt+R`, folder sizes `Ctrl+Alt+S`, disk usage `Ctrl+Alt+D`, hotlist `Ctrl+Alt+B`, quick filter `Ctrl+Alt+F`; redo is `Alt+Shift+Backspace`.
- The *VSCode* preset is now *Standard* (`vscode` still works as a name).
- `Alt+F3` opens the alternative viewer again.
- The `F2` user menu offers new tab (`T`), open in a new tab (`O`) and close tab (`W`) while `usermenu.toml` defines no commands of its own.

### Migration

- Your keymap is updated automatically when the files in `keymaps/` are copies Pairee wrote; a copy you edited is kept and the new version is saved next to it as `<name>.toml.new`.
- `[custom_bindings]` in `keybindings.toml` becomes `[overrides.all]`. An override now replaces the action's keys and takes the key from the action that had it, instead of being rejected.
- Plugin `[keybindings]` tables keep working; `[[commands]]` is the new format.

### Added

- Undo and redo of file operations: `Alt+Backspace` / **Files → Undo** reverses the last rename, multi-rename, move, copy (only the new copies are deleted, never a file that overwrote another one), make folder, create link or send to trash (restored from the Recycle Bin / trash on Windows and Linux), and `Ctrl+Y` / **Files → Redo** repeats it. The menu shows the operation (*Undo: Move (3 items)*); a confirmation lists what will be reversed. Every entry is checked first (still there with the same size and date, original location free) and whatever changed is skipped and reported, never overwritten. Undo and redo run through the Transfer Engine and the rename executor. The journal keeps the last 50 operations in memory; permanent delete, wipe and SSH transfers are recorded as not undoable.
- Multi-rename tool (`Ctrl+Shift+F6` in Norton, **Files → Multi-Rename**) for the selected items: name and extension masks with `[N]`, `[N2-5]`, `[E]`, `[P]`, `[C]` (start, step, digits) and `[Y][M][D][h][m][s]` placeholders, search & replace (plain or regular expression, optional case-insensitive), case transform, and a live old → new preview that flags empty, invalid, duplicate and already-existing names. Renames are ordered so nothing is overwritten (swaps go through a temporary name) and are undone if one fails. Works on local and SSH panels.
- **Commands → Synchronize folders** (Total Commander "Synchronize dirs"): compares both panel folders recursively in the background (size and modification time with the configurable tolerance, optionally file contents with the transfer hash algorithm; filter mask with include/exclude globs; hidden files can be ignored), lists every difference with an action per item (copy →, copy ←, delete, skip) and totals of files and bytes, and applies the plan as Transfer Engine copy/delete jobs. Directions: left → right, right → left, both ways (newer wins) and mirror (deletes extras on the right, after an explicit confirmation).
- Folder shortcuts can now be assigned: **Commands → Folder shortcuts** lists slots `Ctrl+Alt+1` … `Ctrl+Alt+9`; `Ins`/`Space` (or the slot digit) assigns the current folder and `Del` clears it. Shortcuts are saved in `bookmarks.toml` in the config folder.
- The directory hotlist (`Ctrl+\`, also **Commands → Directory hotlist**) is now persistent: `Ins`/`+` adds the current folder, `Del`/`-` removes an entry. Default entries are localized.
- The Git panel has a key in every built-in keymap, as the menu already advertised.
- Built-in keymaps now pick up newly shipped bindings even when an older copy of the keymap file exists in the config folder (user-defined chords always win).
- Editor and viewer honor the "Tab size" settings when displaying tab characters.
- Built-in editor: undo/redo (`Ctrl+Z` / `Ctrl+Y`, typing runs are one step), save as (`Shift+F2`), `Tab` key, `Home`/`End` and `Ctrl+Home`/`Ctrl+End`, horizontal scrolling for long lines, and `F6` in the viewer opens the file in the editor. Line endings (LF/CRLF), the final newline and the UTF-8 BOM are preserved on save. Saving asks before overwriting a file that another program changed or an existing "save as" target. Files that are not valid UTF-8 or larger than 64 MiB are refused with an explanation instead of being corrupted.
- Built-in editor: text selection with `Shift` + arrows/`Home`/`End`/`PgUp`/`PgDn`/`Ctrl+Home`/`Ctrl+End`, `Ctrl+A` and mouse drag (the mouse wheel scrolls); vertical block selection with `Alt+Shift` + arrows or `Alt` + drag; copy/cut/paste with `Ctrl+C`/`Ctrl+X`/`Ctrl+V` (also `Ctrl+Insert`/`Shift+Delete`/`Shift+Insert`) through the system clipboard, falling back to an internal clipboard over SSH or without a display. Typing, `Backspace` and `Delete` replace the selection, each paste or cut is one undo step, and bracketed paste inserts every pasted line. The key bar shows `Shift+F2` (save as) and `Shift+F7` while `Shift` is held, and `F3` (next match).
- Editor settings that had no effect now work and are back in **Options → Configuration → Editor/Viewer**: expand tabs, auto indent, show line numbers, cursor at the end, lock editing of read-only files and warn when opening read-only files.
- Panel visibility, view mode, sort order and long-names mode from the last **Save setup** are the defaults of the panels when there is no session to restore.
- Session restore (new setting **Restore last session**, `restore_session`, on by default, **Options → Configuration → Interface**): on exit Pairee saves every tab of both panels (folder, archive, view, sort, filter, name, lock, entry under the cursor), the shown tab per side, the focused side, panel visibility and Quick View to `session.toml` (atomic write, owner-only on Unix) and reopens them at startup. Missing folders open their nearest existing parent; SFTP tabs are saved by SSH preset name (never a password) and reconnect only when shown, falling back to the home folder with a notice; a damaged file is ignored with a logged warning and kept as `session.toml.bak`.
- Command-line folders: `pairee <left> [<right>]` opens them in the shown tab of each panel (overriding the restored ones; a file opens its folder with the cursor on it). `--cwd-file <file>` writes the focused panel's folder on exit so a shell wrapper can `cd` there, and `--print-cwd` prints it; wrapper functions for bash, zsh, fish and PowerShell are in the user guide and README.
- The "natural" sorting collation now sorts numbers inside names numerically.
- `pairee.fs.data_dir()` returns the plugin's private data directory, the only location an untrusted plugin may write to.
- Support for untracked files in the Git diff viewer, allowing inspection of newly added files with full contents.
- Home and End key navigation in the unified Git diff viewer.
- Context-sensitive empty list notifications across all Git panel tabs (Log, Branches, Stash, and Tags).
- Full suite of unit tests for file diffs (staged, unstaged, untracked), commit diffs, and stash diffs.
- Clipboard paste support (`Ctrl+V`) in the Git clone dialog to easily paste repository URLs and target directory names.
- Detection and notice for modified and untracked binary files in the unified Git diff viewer.
- Guard and modal error notification preventing deletion of the currently checked-out branch in the Git panel.
- Validation guard preventing commit amend (`Ctrl+A`) on repositories without prior commits.
- Protection and modal alert preventing push and pull operations while HEAD is in detached state.
- Mode localization (`Soft`, `Mixed`, `Hard`) in Git commit reset confirmation prompts.
- Informative notice when attempting to commit with clean working copy and no amend mode.
- Internal viewer (F3) and Quick View detect the text encoding: byte-order mark (UTF-8, UTF-16 LE/BE), UTF-16 without a mark, UTF-8, and otherwise the most likely legacy code page via `chardetng` (Windows-1252/Latin-1, other Windows/ISO code pages, Shift-JIS, EUC, GBK, Big5...), decoded with `encoding_rs`. Text in another encoding is no longer treated as binary. The viewer shows the encoding in its new status line and `F8` opens a list to switch it manually. New settings `viewer_autodetect_codepage` and `viewer_default_codepage` (**Options → Configuration → Editor/Viewer**).
- Plugins can declare the programs they need in `manifest.toml` (`[permissions] commands = [...]`); the Plugin Manager shows them in the plugin details.
- Folder sizes: `Space` or `F3` on a folder, or **Commands → Folder sizes** (selected folders, or all of them), computes the size in the background and shows it in the size column and status line until the directory changes; `Esc` cancels. Symbolic links are not followed, hard links count once on Unix, and folders that could not be read completely are marked with `+`. Works on SFTP panels too.
- Disk usage view (**Commands → Disk usage**): ncdu-like list of the current folder sorted by size with percentages and bars, cancellable scan with live progress, navigation into subfolders and back, deletion through the regular delete confirmation and rescan (`r`/`F5`). Scan results are cached per folder.
- Archives as folders: `Enter` or `Ctrl+PgDn` (new `open_archive` action) on a zip, tar, tar.gz/tgz or 7z file opens it in the panel; subfolders open with `Enter`, the title shows the path inside the archive and `..` (or `Backspace` / `Ctrl+PgUp`) at its root returns to the containing folder with the cursor on the archive. `F5` copies the selection out through the Transfer Engine with the safe extractor (no traversal, no writing through links, no overwrite, size limits). Zip archives also accept copies into them, new folders (`F7`) and deletions (`F8`), applied by rewriting the archive to a temporary file and atomically replacing it; tar and 7z archives are read-only. Unsupported actions inside an archive (and archives on SSH panels or inside other archives) show a clear message. Plain `.tar` files are now recognized, and `F7` on an SFTP panel now creates the folder on the server.

- Folder tabs per panel: a new tab (`Ctrl+Alt+T` in Norton, `Ctrl+T` in Standard) opens on the current folder, `Ctrl+Alt+O` or `Ctrl+Enter` opens the folder or archive under the cursor in a new tab, `Ctrl+Alt+W` closes a tab (never the last one), `Alt+PgDn`/`Alt+PgUp` (also `Alt+Right`/`Alt+Left` in Norton) switch, `Alt+Shift+PgUp`/`Alt+Shift+PgDn` move a tab and `Alt+1` … `Alt+9` jump to a tab. Each tab keeps its own folder and source (local, SFTP, archive), cursor, selection, view, sort, filter and folder sizes, and keeps loading in the background while another tab is shown. A one-line tab bar appears above a panel with more than one tab (new setting **Always show tab bar**, `always_show_tab_bar`); titles are shortened with `…`, a click switches tabs and a middle click closes one. **Left/Right → Tabs** lists every tab command, plus **Rename tab** and **Lock tab** (a locked tab stays on its folder and opens other folders in new tabs). `Ctrl+Tab` and `Ctrl+W` keep switching screens and opening the task list.
- Automatic panel refresh: the folder shown by each side's active tab is watched with native notifications (`notify`, non-recursive) and reread in the background when another program changes it, keeping cursor and selection and without the "Loading…" title; Git badges are updated with the listing and computed folder sizes of changed folders are measured again. Changes are coalesced (250 ms of quiet, at most 2 s during a sustained burst such as a large copy: about 6,000 events in 3 s give 2 rereads). Network shares (SMB/NFS mapped drives, UNC and `\\wsl$` paths), 9p/drvfs/FUSE mounts on Linux and folders whose watch cannot be set up are polled instead (modification time + entry count). Folders above `disable_panel_update_object_count` are not refreshed automatically at all, as the setting's name says. Archive tabs are not watched; SFTP tabs are polled over their connection (`stat` + listing through the panel source) when the new setting **Also poll SFTP panel folders** (`auto_refresh_ssh`, off) is on, every **SFTP poll interval** (`auto_refresh_ssh_poll_secs`, 30 s). New settings **Refresh panels automatically when folders change** (`auto_refresh`, on) and **Poll interval for network folders** (`auto_refresh_poll_secs`, 3 s) in **Options → Configuration → Panel**.
- SFTP panels get back what the panel source refactor had marked as unavailable: renaming in place works on the server (refusing an existing name, undoable), `F4` edits a remote file through a private local copy that is uploaded on save after checking that the original did not change meanwhile (size and time; asks before overwriting), and `Ctrl+A` shows permissions, numeric owner and modification time and changes the mode with SFTP `setstat` (`chmod`). The same `F4` flow edits files inside zip archives. A move between two panels on the same SFTP connection (a server-side rename) is now journaled and can be undone; other SSH copies, moves and deletions stay "not undoable".
- `.tar.bz2` / `.tbz2` / `.tbz` and `.tar.xz` / `.txz` archives open as folders, list in Quick View and extract natively (pure-Rust `bzip2` and `lzma-rust2` decoders, so static musl builds are unaffected). A bare `.bz2` / `.xz` file is not treated as a folder.
- Archives inside archives open as folders (read-only): the inner archive is extracted to a private temporary file, in the background on its first listing and up to 512 MiB, then listed, viewed and previewed like any other archive; `..` at its root returns to the containing archive. Copies, edits and deletions inside a nested archive are refused with a message.
- Default keys for **Folder sizes** and **Disk usage** in every built-in keymap (`Ctrl+Alt+S` / `Ctrl+Alt+D` in Norton; a test checks it).

### Improved

- **Commands → Compare folders** is now recursive (a folder on both sides is reported as different when anything inside differs) and runs in the background with a progress popup; `Esc` cancels it.
- The Screens menu and the development-plugin picker now use the theme's selection colors, like the other list popups.
- Text fields in dialogs (make folder, rename, copy/move destination, compress, apply command, describe, link, filters, select group) now share one input box: the cursor can be moved with Left/Right/Home/End, Delete removes the character under it, `Ctrl+V` pastes from the clipboard, and non-ASCII text is edited by whole characters.
- Panels are now read in the background: the directory listing, SFTP listing, Git status and free space no longer block the interface, the panel title shows "⟳ Loading…" while a read is in progress, and the cursor and selection are kept when the new listing arrives. Entering a directory rereads only that panel, and Git status is computed only for the listed directory instead of the whole repository.
- Git fetch, pull, push, push tags, remote branch deletion and clone now run in the background with a progress popup (objects and bytes transferred); `Esc` cancels the operation. The Left/Right menus no longer open the repository while drawing.
- Quick view loads previews in the background after the cursor settles (no more stalls when scrolling through large files), caches recent previews per file version, and reads at most 16 MiB per file. The F3 viewer reads files page by page through a small block cache with a line index built in the background, so multi-gigabyte files open instantly with bounded memory (the status line shows the line count growing while indexing); hex mode uses the same paged reads. Viewer search (`F7`, `F3` to repeat) runs in the background over the whole file, shows its progress and is cancelled with `Esc`. Quick View reads only the first 256 KiB of a text file. The viewer shows the error instead of an empty viewer when the file cannot be read.
- The Git panel opens immediately and reads status, log, branches, stashes and tags in the background (the title shows "⟳ Loading…"); refreshing after an operation or with `r`/`F5` keeps the current contents on screen until the new data arrives, outdated results are discarded, and older log pages load in the background while scrolling. Loading the panel no longer reads the repository on the UI thread. After applying a stash the success notice now opens over the panel instead of closing it.
- Local Git panel operations (stage, unstage, stage/unstage all, discard, add to `.gitignore`, file/commit/stash diffs, commit, stash save/apply/pop/drop/clear, branch create/rename/delete/checkout, merge, rebase, reset, cherry-pick, revert, tag create/delete, remotes) no longer touch the repository on the key handler: they run as background jobs (one generic `app::git_local` job), the panel title shows "⟳ Working…" while one runs, the panel is then re-read by the background loader, and failures that used to be silent (stage, unstage, `.gitignore`, diff) now open the localized error over the panel. Success and conflict notices open over the panel instead of closing it.
- Quick view loads previews in the background after the cursor settles (no more stalls when scrolling through large files), caches recent previews per file version, and reads at most 16 MiB per file. The F3 viewer also loads in the background, reads at most 64 MiB (larger files are shown truncated with a notice) and shows the error instead of an empty viewer when the file cannot be read.
- Detailed, Owners and Links views no longer read file attributes on every repaint, and the free-space footer no longer queries the disk on every repaint; both are refreshed with the listing.
- Release builds now use thin LTO, a single codegen unit and stripped symbols for a smaller, faster binary.
- Untracked file badges and labels in Git panel now render in Magenta for consistent contrast and readability across dark backgrounds.
- Enhanced scroll behavior in the Git diff viewer for short files.
- Centralized all Git operation error alerts, conflict notifications, confirmation prompts, and buttons into localization catalogs with zero hardcoding.
- Internal: the "do not overwrite an invalid `config.toml` until confirmed" lock and the startup load error now live in `AppConfig` (`ConfigLoadState`) instead of process-wide globals.
- Internal: the panel source port gained an `attributes` capability (`Vfs::attributes` / `Vfs::set_attributes`), and one-off background changes of a non-local source (`AppState::start_vfs_task`) return a follow-up command that runs on the UI thread (open the editor, show a dialog).
- Internal: panels, folder sizes, the disk usage view, multi-rename and SSH copy/move/delete now go through one panel source port (`fs::vfs::Vfs`, Ports & Adapters) with local and SFTP adapters and capability flags, replacing the separate `DuSource`, `RenameBackend` and `RemoteFs` traits and the per-feature "local or SSH" branches. Panels keep a `PanelSource` instead of an optional SSH connection. Folder links inside a tree uploaded or downloaded over SSH are created as folders but not followed.
- The viewer (`F3`) and Quick View read through the panel's source: entries of an archive panel and files on SFTP panels open in the viewer and preview (read into memory, up to 64 MiB; local files are still paged from disk). Images are decoded from the bytes read, so they preview inside archives too.
- Internal: each panel side now holds a list of folder tabs (`app::state::tabs`); a tab owns the whole panel state (location and source, listing, cursor, selection, view, sort, filters, folder sizes) and its background jobs, identified by a stable `TabId`, so listings and SSH connections finish in the tab that started them even after switching tabs. Tabs describe themselves as a plain, serializable `TabSpec`.
- Internal: `bookmarks.toml`, `history.toml` and the new `session.toml` share one TOML state-file store (`config::toml_store`): tolerant reads and atomic writes (owner-only `0600` on Unix); the history file is no longer rewritten in place.
- **Commands → Compare folders** reads both panels through their source, so a folder inside an archive or on an SFTP server can be compared with any other panel (content hashes are computed from the source too). **Synchronize folders** also works with folders inside archives (zip archives accept the copies and deletions); only SFTP panels are refused, with a clearer message.
- Internal: no function is longer than 100 lines any more (`clippy::too_many_lines` is enforced in CI): long key, action and plugin-request dispatchers became per-group handlers and tables, and long renderers small render steps; duplicated code is down to 0.73% (jscpd).

### Deprecated

### Removed

- External editor support: Pairee edits files only with its built-in editor. F4 and every other "edit" entry point always open the internal editor. The `editor_use_external` and `default_editor` settings are gone (old `config.toml` files that still contain them load fine), and the default file associations no longer launch `notepad`/`nano` for text files; untouched old default rules of that kind are removed from `associations.toml` on load.
- Settings that had no effect (file descriptions, info panel details, dialog/command-line editing, editor code pages and blocks, most viewer options, plugin manager flags, `git_auto_detect`, `transfer_engine_enabled` and some confirmations) were removed from the configuration, the dialog and the manuals. Old `config.toml` files that still contain them load fine; the keys are dropped on the next save. See `docs/technical/settings-audit.md`.
### Fixed

- Keymaps: the `Ctrl+Shift+<letter>` bindings of the shipped presets (copy path, command palette, key overlay, SSH and, in VSCode, make folder, view, history, refresh, tree, quick view) were rejected by the key parser and never worked; they are now written as `Ctrl+<UPPERCASE>` and the old spelling is accepted in user files. The VSCode keymap no longer binds `F2` twice (user menu moved to `Alt+U`) nor `Ctrl+F` twice (find file is `Ctrl+Shift+F`), swap panels is `Ctrl+U` (it collided with SSH), `Ctrl+,` (settings, written `Ctrl+Comma`) and `Ctrl+.` (hidden files) now load, and the NeoVim keymap lost an unknown `change_panel_tab` entry. A test loads the three presets and requires zero errors, warnings and duplicate chords.
- F-key bar: the panel rows (plain, `Shift`, `Ctrl`, `Alt`) are now built from the active keymap through one action → label table, so `Shift+F1`–`F3` (pack, unpack, archive commands), `Shift+F9` (save setup), `Shift+F10` (context menu), `Alt+F11`/`Alt+F12` (histories) show their labels, and keys a keymap leaves unbound are blank instead of showing Norton defaults. `Ctrl+P` now also cycles to the `Shift` row.
- Built-in editor: block selection without `Alt+Shift` + arrows, which Windows Terminal keeps for itself: `Ctrl+B` toggles block mode (the status line shows it), where `Shift` + arrows and mouse drags select a vertical block; `Ctrl+Alt+Shift` + arrows also select a block.
- Multi-rename preview: the table has a scrollbar (drag or click) and scrolls with the mouse wheel. The mouse wheel now scrolls the list or text under the pointer (Git panel, histories, help, transfer lists, panels…) instead of always the topmost one, three rows per step; away from any scrollable view it keeps scrolling the topmost.
- Disk usage view: deleting an item on an SFTP panel left it in the list until a rescan; deleted items now leave the tree when the delete job finishes, for every source, instead of the view polling the local disk on every frame.
- Folder sizes were kept after a reread of the same folder even when a folder's contents had changed; folders whose modification time changed in the new listing are now measured again (watcher-reported changes still invalidate at once).
- Copying into a zip archive no longer silently replaces entries that already exist: the copy dialog's conflict choice (overwrite, overwrite older, skip, rename, ask with the usual conflict dialog) applies, through the same resolver as local copies. Copies into or out of archives and deletions inside them now appear in the undo journal as not undoable instead of not at all.
- Auto-refresh: a file created or deleted right after entering a folder (while its watch was still being set up) never showed up until the next change; a folder modified just before its monitor is armed is now reread once.
- Archives: copying a single item out of an archive (or a single file into a zip) with the destination `F5` suggests (`<folder>/<name>`) created a folder with the item's name and put the item inside it (`b.txt/b.txt`); the suggested path is now the target itself, as for local copies.
- Copy/move filter masks: an exclusion such as `!target` now also skips folders with that name (it only applied to files, so excluded folders were still copied in full).
- Folder compare: files copied to or from FAT/exFAT drives were reported as "Different" because the modification-time tolerance was 1 second; it is now 2 seconds and configurable with `compare_mtime_tolerance_secs` in `config.toml`. On Windows and macOS names are matched ignoring case (`README.txt` and `readme.txt` are the same file there), and comparing a remote (SSH) panel now shows a clear message instead of reading a local path with the same name.
- Configuration dialog: editing the plugin developer folder now shows the text being typed (it kept showing the old path), and text fields there support cursor movement and paste like other dialogs.
- Search highlighting in the viewer and editor no longer misaligns (or can panic) on lines containing characters whose lowercase form is longer, such as 'İ'.
- Git panel: the "rename branch" prompt opened with no field focused (typing did nothing until the arrows were pressed); it now starts on the name field.
- Create link: typing `s` or `h` in the link name switched between symbolic and hard link instead of inserting the letter; the link type is now toggled with `Tab` (shown in the dialog hint).
- Move (F6) with "Confirm move" turned off ignored the transfer settings (it always disabled attribute preservation, write-cache bypass and symlink handling and asked on conflicts); it now uses them exactly like Copy does.
- Removed several crash paths: Git panel sub-dialogs, copy/move filter and tree prompts no longer `unwrap` the open dialog, file panels never slice out of range while drawing, and popups are no longer cloned on every key press (the Git panel and image quick view were deep-copied per key).
- Transfers: a panic in one transfer no longer cascades into crashes of the whole application through poisoned locks; the "file exists" prompt no longer polls every 100 ms (the worker is woken by the answer or by cancelling the job), and copy progress updates are coalesced so a fast copy cannot flood the interface.
- File owner names on Linux/macOS: `/etc/passwd` is parsed once per session instead of being re-read for every file whose owner is unknown.
- SSH: blocking SSH/SFTP calls now time out after `ssh_timeout_secs` seconds (new setting in `config.toml`, default 30; 0 disables it) instead of hanging forever on a dead server. Connecting and SSH copy/move/delete jobs run on the blocking thread pool, and the panel title no longer locks the SSH session while drawing.
- SSH: deleting a remote folder with nested subfolders failed because a directory was removed before its subdirectories were emptied; remote recursive delete now removes children first, and symbolic links to directories are removed as links instead of being followed.
- Compressing a folder to ZIP now keeps its subfolder structure; previously file names were glued together (e.g. `projectsubfile.txt` instead of `project/sub/file.txt`).
- The "Save commands / folders / view and edit history" settings are now honored: disabled categories are no longer written to or restored from `history.toml`.
- Symbolic links to directories are listed and opened as directories instead of files.
- On Windows, files with the Hidden attribute are hidden unless "Show hidden files" is on.
- Delete to Recycle Bin now uses the system trash on Linux, macOS and Windows; when the trash is unavailable the item is kept and an error is shown, instead of being deleted permanently.
- "Disable panel update if object count exceeds" no longer prevents opening a large directory; it only skips automatic rereads of the same directory, and `Ctrl+R` always rereads.
- Keyboard shortcuts help: removed the duplicated `Ctrl+L` entry, repaired the selection table, documented that `Ctrl+H` / `Ctrl+I` / `Ctrl+M` need the kitty keyboard protocol (with rebinding examples), and fixed broken links to other manuals.
- Fixed crashes in the built-in editor, the Git commit prompt and editor search when typing or moving the cursor over non-ASCII text (e.g. `ñ`, `á`, emoji, combining accents); cursor movement, Backspace and Delete now operate on whole grapheme clusters via a shared text-input helper.
- Fixed the terminal being left in raw mode / alternate screen with mouse capture after a crash: a panic hook now restores the terminal and logs the panic before printing it.
- Fixed an invalid `config.toml` silently falling back to defaults and later being overwritten: the file is now backed up to `config.toml.bak`, a localized error is shown at startup, and it is not overwritten until the user confirms via Options > Save setup.
- Failed writes of `config.toml` during startup are now logged instead of ignored.
- **Security:** Untrusted plugins now always have `pairee.fs` jailed to their own directory (read) and private data directory (read/write), regardless of Secure Mode; previously they had unrestricted filesystem access unless Secure Mode was enabled.
- **Security:** Secure Mode can no longer be disabled from Lua: the flag is captured in Rust instead of being read from the writable `pairee._secure_mode` global (now informational only).
- **Security:** Plugin path checks now normalize `..` and resolve symlinks through the nearest existing parent, closing a Secure Mode bypass via `..` on non-existent paths.
- **Security:** User menu commands expand `{f}` / `{p}` in a single pass, so a file name such as `;id;{p}` can no longer break shell quoting.
- **Security:** Registry plugin installs reject `[files]` entries that escape the plugin directory, validate plugin name/author, and verify each file's SHA-256 before writing it to disk.
- **Security:** The self-updater now requires the release `.sha256` asset, only downloads from `https://github.com/FittyAr/Pairee/releases/download/`, verifies the artifact in memory and installs from that same buffer (no shared, predictable `pairee_update` temp dir, no verify→extract race). SHA-256 now uses the `sha2` crate instead of a hand-rolled implementation.
- **Security:** Secure wipe no longer follows symbolic links or junctions: wiping a link removes only the link and never overwrites its target.
- **Security:** The 7-Zip helper downloaded on Windows is verified against a pinned SHA-256 before use; RAR/ISO extraction via external 7z now refuses to run when the archive cannot be listed and validated first.
- **Security:** Archive extraction (zip, tar.gz, 7z, RAR/ISO) never overwrites existing files (they are skipped and listed in the job results), never writes through symlinks already present in the destination, and aborts archives with more than 500,000 entries or 32 GiB of uncompressed data.
- **Security:** `config.toml` and other config files are written with `0600` permissions on Unix.
- **Security:** Secure Mode's plugin command blacklist normalizes names (case, path, `.exe`/`.cmd`/`.bat`… extensions, version suffixes) and now also blocks `wscript`, `cscript`, `mshta`, `rundll32`, `env`, `osascript`, `busybox`, more shells and interpreters, and command wrappers.
- **Security:** Plugin Lua states have a memory limit and a watchdog that aborts runaway scripts (e.g. infinite loops) instead of freezing Pairee.
- **Security:** `install.sh` / `install.ps1` fail on HTTP errors (`curl -fsSL`), validate the release tag and verify the downloaded archive against its `.sha256` before extracting.
- Fixed file panel views to properly honor the `git_enabled` setting when rendering Git status badges.
- Fixed silent no-op when attempting to delete the active checked-out branch in the Git branches tab.
- Fixed obscure failure when attempting to toggle commit amend on an empty repository without previous commits.
- Fixed duplicate placeholder replacement in branch merge confirmation dialog which mistakenly duplicated the source branch name instead of showing the target branch.
- Fixed duplicate placeholder replacement in commit reset confirmation dialog which hid the reset mode (Soft/Mixed/Hard).
- Fixed newly initialized repositories with zero commits showing `(detached HEAD)` instead of their initial branch name (e.g. `master` or `main`).
- Fixed push tags without configured remotes failing with obscure libgit2 error.
- **Security:** Secure Mode now uses a command allowlist for plugins instead of a name blacklist: a plugin may only run programs declared in its manifest, by name, resolved through `PATH` (no explicit or relative paths, no `.bat`/`.cmd`), and shells or interpreters are refused even if declared or reached through a symlink. A renamed binary can no longer slip through.
- On Windows, commands run from the command line, the user menu and apply-command now reach `cmd.exe` unmodified: quotes are no longer mangled, and file names containing `%VAR%`, `&`, `^`, `!`, `(`, `)` or quotes are passed literally instead of being expanded or split.
- **Security:** On Windows, opening a file with no association uses the system handler directly (`ShellExecuteW`) instead of `cmd /c start`, so the file name is never parsed by the shell.
- **Security:** Jailed plugin file operations (`pairee.fs` read, write, mkdir, remove, rename, copy, list) now run through a directory handle of the allowed root, so a folder swapped for a symlink or junction after the path check can no longer redirect them outside the jail.
- **Security:** Updates are now signed: the self-updater requires a minisign signature (`.minisig`) for the downloaded release asset in addition to the SHA-256 checksum and refuses to install if it is missing or invalid. The install scripts verify the signature when `minisign` is installed.



---

## [v0.8.1] - 2026-09-22

### Added

- Remote branch checkout support: selecting a remote branch in the Git panel now automatically creates the local branch, sets up upstream tracking, and checks it out.
- Remote branch merging support directly from the Git branches list.
- Granular staging support in Git panel with visual `[staged]` and `[staged+]` status indicators.
- Keybindings in Git Status tab: `a` to stage all changes, `A` to unstage all changes, `x`/`Delete` to discard changes with confirmation dialog, `i` to add path to `.gitignore`, and `X` to abort in-progress merges.
- Commit amend support (`Ctrl+A` toggle in commit dialog).
- Multi-remote management dialog in Git panel (`R` in Branches tab) to list, add, and remove remotes.
- Remote branch deletion directly from the Branches tab with confirmation dialog.
- Automatic upstream tracking configuration (`--set-upstream`) when pushing branches without an upstream.
- Branch creation from any selected commit in the Git Log tab (`b`/`n`).
- Tag creation from any selected commit in the Git Log tab (`t`).
- Cherry-pick and Revert operations with confirmation dialogs from the Git Log tab (`c` and `r`).
- Clipboard copy of commit SHA in Git Log tab (`y`).
- Incremental pagination and continuous loading when scrolling through commit history.
- Stash entry diff inspection (`d` in Stash tab).
- Stash clearing operation (`C` in Stash tab) with confirmation dialog.
- Include untracked files toggle (`Ctrl+U`) in Stash Save prompt.
- Interactive branch rebase (`b` in Branches tab) with confirmation dialog.
- Ahead and behind commit counter indicators (`[↑X ↓Y]`) displayed for local branches.
- Dedicated Tags tab in Git panel (`git_tab_tags`) displaying tags with target commit hash and annotated messages.
- Full tag management in Git panel: create (`n`), delete (`d`/`Delete`), checkout (`Enter`), and push tags to remote (`u`).
- Git repository initialization action (`GitInit`) accessible from top menu to initialize repositories directly in the active panel.
- Interactive Git Clone dialog (`GitClone`) accessible from top menu with HTTPS/SSH credentials and auto-derived target directories.
- Active Git branch indicator in navigation panel headers (e.g. `[git: main]`).
- File Git status indicators (`[M]`, `[A]`, `[?]`, `[D]`, `[!]`) and status color highlighting in all file navigation panels.

### Improved

- Dynamic remote resolution: git operations (`fetch`, `pull`, `push`) now automatically use the branch's tracked remote instead of hardcoding `origin`.
- Authentication expanded with support for `id_ed25519`, `id_ecdsa`, and standard Git Credential Manager for HTTPS.
- Git branch list now filters out symbolic `*/HEAD` references (such as `origin/HEAD`).
- Git checkout confirmation dialog now safely returns to the Git panel upon cancellation and refreshes file explorer panels upon success.
- Git commit prompt commits only staged files when files are explicitly staged.

### Changed

### Deprecated

### Removed

### Fixed

- Resolved Linux and cross-platform Clippy linter warnings (`collapsible_if`, `missing_transmute_annotations`, `io_other_error`, `let_and_return`) in CI pipelines.
- Addressed `cargo deny` advisory `RUSTSEC-2017-0008` (unmaintained transitive dependency `serial` pulled by `portable-pty`).

---

## [v0.8.0] - 2026-09-08

### Added

- Which-key overlay (`Ctrl+Shift+K`) lists the live keymap chords with labels, fuzzy-filters them, and runs the selected action with Enter. While a multi-key sequence is in progress, a prefix hint shows the remaining chords (same `keybinds` map, not a second keymap). Esc cancels the prefix.
- Copy path (`Ctrl+Shift+C`, Files menu, command palette) puts the hovered or tagged full path(s) on the OS clipboard. Command palette is bound as `Ctrl+Shift+P` in the shipped keymaps.
- Short threat model (`docs/THREAT_MODEL.md`) for plugins, SSH presets, updates, and the elevated helper.
- Structured tracing architecture (`tracing`, `tracing-subscriber`, `tracing-appender`) with rolling daily logs and environment filter control.
- Cross-platform POSIX and Windows signal handling (`SIGTERM`, `SIGINT`, `SIGHUP`, `SIGQUIT`, and console control events) for clean TUI restoration.
- CI test coverage workflow using `cargo-llvm-cov` to measure and report codebase test coverage.

- Plugin confirm, input, and which-key dialogs are real TUI overlays (`pairee.confirm` / `pairee.input` / `pairee.which`); Enter/Esc (and Y/N) reply to the waiting plugin.
- Typed `File` userdata (`name`, `path`, `url`, `size`, `is_dir`, `is_symlink`) and `pairee.cx` (cwd, hovered, selected) filled inside `pairee.sync`.
- Lua `File` metadata: `mime`, `mtime`, `is_hidden`, `is_exec` (Lua API **1.1.0**).
- Plugin filesystem extras: `mkdir`, `remove`, `rename`, `copy`, `read_dir`, and `file()` (File userdata).
- `pairee.Command` process builder with piped `Child` streaming (`write_all`, `read`, `wait_with_output`).
- Optional feature flags in Settings → System: SSH, plugins, and image preview (Git already had a toggle). Existing configs stay enabled.
- EN/ES translation keys are now complete and checked in CI (`scripts/check_translations.py`, `docs/i18n.md`).
- Parser smoke-fuzz tests (globs, descript.ion, plugin manifests, settings TOML) so junk input cannot panic.
- CI tests run on macOS as well as Linux and Windows.
- First-run keymap onboarding (Norton / Neovim / VS Code). Existing configs skip the dialog.
- Versioned Lua plugin API **v1.1.0** (`pairee._lua_api_version`, `docs/api/lua/`).
- CI acceptance plugins under `tests/plugin_acceptance/` (surface, fs, cx/utils, Command echo).
- `pairee.emit`, `pairee.notify`, and `pairee.file_cache` are callable functions (they were nested tables).
- Improvement tracking document at `docs/IMPROVEMENT_PLAN.md` with phased roadmap and progress checkboxes.
- Integration tests under `tests/` cover isolated temp workspace, Settings TOML roundtrip, shipped keymap presets, packaged EN/ES keys, AppState panel roots, and zip extract.
- Project-level `rustfmt.toml` and `clippy.toml` for consistent CI quality gates.
- Declared MSRV (`rust-version = "1.88"`, required by `tui-scrollbar`) and package metadata in `Cargo.toml`.
- Transfer Strategy backends (`local` / `ssh`) under `src/fs/transfer/backend/` with unified job submission.
- Command palette (`Ctrl+Shift+P`) to filter and run logical actions.
- Fractional scrollbars via `tui-scrollbar` (shared helper in `src/ui/scrollbar.rs`) on help, viewer/quickview, history lists, transfer panel, git panel, and related popups.
- Mouse drag and jump-to-click on scrollbars (`ScrollBarInteraction`, hit targets registered each frame, `EnableMouseCapture`).
- Unicode-aware file-name truncation helpers (`unicode-width` + `unicode-segmentation`) for panel columns.
- Bracketed paste: pasted text lands in the CLI or the open text prompt (rename, apply command, mkdir, …) as one string instead of fake keystrokes.
- Settings → Interface shows keymap validation (errors, warnings, bound count) and a “View keymap issues” overlay. Far-style `Gray+` / `Gray-` / `Gray*` aliases are documented as mapping to `Plus` / `-` / `*`.
- CI draw/resize smoke tests via `ratatui` TestBackend (not a substitute for a human pass on Windows Terminal / conhost / Linux).
- CI `cargo deny` job checks licenses, RustSec advisories, yanked crates, and crate sources (`deny.toml`).

### Improved

- Complete codebase modularization under the Single Responsibility Principle (SRP), bringing all `.rs` files across the project strictly below 300 lines (zero files exceed 300 lines).
- Decoupled `PopupType` variants into dedicated sub-structures (`GitPanelState`, `SshConnectPromptState`, `ConfigurationDialogState`, `PluginMenuState`, `CopyMovePromptState`) to keep overlay payloads modular, lightweight, and maintainable.
- Background Terminal (`command &`) and apply-command run on a real PTY (Windows ConPTY / Unix pty), so programs that check for a TTY can emit colors and use normal line buffering.
- Apply-command (`Ctrl+G`) opens the Terminal screen and shows captured stdout/stderr with ANSI colors, while the Transfer Engine still tracks progress.
- Command palette entries come from a shared `ActionDef` catalogue (`id` + category) instead of a second hardcoded name list.
- Native 7z extract/list uses maintained `sevenz-rust2` instead of unmaintained `sevenz-rust` (Zip-Slip sanitization kept).
- Command palette filters with Helix `nucleo-matcher` (fuzzy ranking) instead of substring `contains`.
- MSRV is **1.93** (required by `sevenz-rust2`).
- Clipboard writes use `arboard` instead of shelling out to `clip` / `xclip` / `wl-copy` (update “copy command” and Copy path).
- Background Terminal screen (`command &`) renders ANSI SGR colors from captured stdout/stderr instead of showing raw escape codes.
- Full-screen terminal clear runs inside the synchronized-update region, and only on resize or after a native TTY/admin restore.
- Keyboard enhancement and focus-change sequences are enabled only when the terminal supports them (Unix query; Windows CSI push), and popped only if they were pushed.
- File-association and CLI command lines split with POSIX `shlex` (quoted words) on Unix, and quote-aware tokens on Windows so `"C:\\Program Files\\App\\app.exe" %f` stays one program name.
- Keybindings engine rebuilt on the `keybinds` crate: invalid chords are rejected, duplicate chords across actions are rejected, and Norton/Neovim/VSCode presets load from validated TOML.
- TUI draw path uses synchronized updates and dirty-flag rendering to reduce flicker/glitches.
- Scroll indicators use theme colors and proportional thumbs instead of ratatui’s full-cell default.
- Clippy collapsible-if and related lint cleanups so `cargo clippy -- -D warnings` is green again.
- Clippy 1.98 cleanups (`useless_borrows_in_formatting`, `question_mark` in Lua `t()` lookup).
- CI `check` workflow now targets `master`/`main`, runs tests on Ubuntu and Windows, uses Node 24-aligned actions, and rejects crate-level `clippy::all` allows.
- Documentation index (`docs/README.md`) lists design docs with Implemented/Partial/Planned status.
- README (EN/ES) links corrected to `help/en` and `help/es`, project tree updated, plugin system no longer labeled as only planned.
- Transfer worker split into focused modules (scan, delete, copy, helpers) under `src/fs/transfer/worker/` using a facade orchestrator.
- Copy, move, and delete (including SSH) now use the Transfer Engine progress UI instead of the legacy modal-only path.
- Wipe, compress, extract, and apply-command jobs use the Transfer Engine queue and minimized panel (one consistent progress UX).
- Cooperative cancel for archive compress/extract (native formats check cancel between entries; external 7z is killed on cancel).

- Session state grouped into `PanelPair`, `HistoryState`, and `UpdateState` on `AppState`.
- Split oversized UI modules (transfer panel, history lists, settings actions, plugin dev options) into focused files.
- Internal F3 viewer split into `src/ui/viewer/{state,text,hex,image}.rs`.
- Overlay `PopupType` paste handling and plugin widgets live in focused files under `src/app/state/popup/`.
- Overlay dialogs live in `src/app/state/popup/` (`QuickViewDialog` boxed; config settings boxed) so `PopupType` is no longer a huge enum payload.
- Plugin updater, directory listing, and Settings split into focused modules.
- Dialogs use a `DialogStack` (`state.dialogs`) with replace/push/pop instead of a single `Option` popup.
- Background channels (search, SSH, terminal, updates, plugin progress) are polled in place instead of take/put-back.

### Changed

- Application logic lives in the `pairee` library crate; `src/main.rs` is a thin tokio entry so tests can `use pairee`.
- Replaced inherited rustc-style `.gitignore` with a Pairee-specific ignore list.
- Plugin manager core module renamed to `lifecycle` to avoid module-inception nesting.
- Long-running file jobs no longer use a separate modal progress dialog.

### Deprecated

### Removed

- Local temporary `.tmp*` workspaces and the vendored local `example/` reference tree from the working tree (still ignored by git).
- Legacy `ops_worker` spawn stack, `progress_rx` / `BackgroundOpContext`, and the `CopyProgress` modal UI.

### Fixed

- Trusted Lua plugins load again (`StdLib::ALL_SAFE` instead of `ALL`, which rejected `debug` under `new_with`).
- Clippy is enforced without `#![allow(clippy::all)]` in `src/main.rs`.
- Outdated status banners on transfer-engine and plugin-system design docs.

---

## [v0.7.2] - 2026-08-06

### Added

- Interactive dialog for file associations enabling navigation, addition, editing, and deletion, with clear visual prompts and helper hints on keys to use.
- Expanded Git support with comprehensive backend APIs for individual file staging, unified diffs, remote syncing (fetch, pull, push), advanced branch management, stashing, resets, merges, and repository clone/initialization.
- New Git dashboard TUI integration with an interactive 4-tab panel (Status, Log, Branches, and Stash).
- Unified diff viewer modal with syntax-colored lines for additions, deletions, and hunks.
- Interactive popup dialogs for stash creation, branch creation/renaming, and safe confirm-action dialogs for resets, merges, and stashes.
- New Spanish translation and updated English manual for Git integration reference.
- New `F7` Rename action that prompts only for the new filename (with a live collision warning if a sibling already exists).
- `Rename` command added to the **Top Menu Bar → Files** submenu.
- F-key shortcut bar now reads each slot from the active keybinding resolver, so the bar always shows what each F-key actually does.
- `Create folder` (MkDir) action added as a default option in the **User Menu** (`F2`), bindable to key `6`. The action opens the same name prompt dialog used everywhere else.

### Improved

- Alt+G Git panel initialization now populates stash data immediately on launch.
- F2-F12 F-key shortcut bar now matches the actual action each key triggers: F2 = User Menu, F9 = Top Menu, F7 = Rename, F11 = empty (when not bound).
- Bottom F-key bar no longer claims `F11 = Plugin` by default — the F11 slot now renders blank until the user explicitly rebinds the key.

### Changed

- Expanded default file association presets to support a wide range of popular formats (text, code, images, audio, video, documents, and web pages).
- F6 dialog renamed from "Rename/Move" to "Move" only — Rename is its own modal now.
- `Make Folder` and `Plugin commands` moved out of the F-key bar into the **Top Menu Bar → Files** submenu so the bar can focus on the most frequent operations.
- The plugin system (`PluginMenu` action) is no longer reachable from `F11`. It is now accessible exclusively via **Top Menu Bar (`F9`) → Files → Plugin commands**. Power users can still rebind `F11` to `plugin_menu` in `keybindings.toml` if they prefer the old layout.

### Removed

- Default keymap no longer binds `F7` to `MkDir` or `F11` to `PluginMenu`. `MkDir` lives in the User Menu (F2) and `PluginMenu` lives under the top menu bar (F9 → Files). Power users can still rebind the keys in `keybindings.toml`.

### Fixed

- Single file copy target path resolution so copying a file to a target destination path no longer creates an extra directory with the file name.
- F-key bar in `keymaps/*.toml` preset files now reflects the new keymap (F7→Rename, no F7→MkDir, no F11→PluginMenu), so users upgrading keep the bar and behavior in sync.
- Outdated doc comment on `Action::MkDir` that still claimed the action was bound to `F7`.

---

## [v0.7.1] - 2026-07-20

### Added

### Improved

### Changed

### Deprecated

### Removed

### Fixed

- Fixed PowerShell command execution syntax in GitHub Actions workflow (`.github/workflows/release.yml`) during MSIX packaging.
- Fixed directory tree removal when moving folders in the background Transfer Engine so that empty source subdirectories and root folders are completely cleaned up.

---

## [v0.7.0] - 2026-07-20

### Added

- High-performance asynchronous Transfer Engine inspired by TeraCopy, enabling non-blocking background file copying, moving, and deletion.
- Redesigned Transfer Panel with a split two-column layout featuring a vertical jobs queue sidebar, detailed job inspector, options controls, speed statistics, and logs.
- Advanced transfer controls including queueing multiple jobs, pause/resume, file skipping, job cancellation, speed throttling, and error handling options (`halt_on_error`).
- Cryptographic hash verification supporting CRC32, MD5, SHA-1, SHA-256, and BLAKE3 algorithms, with automatic HTML and CSV post-transfer report generation.
- Multiplatform post-transfer automated actions: system shutdown, sleep, hibernate, application exit, and drive ejection.
- Interactive file conflict resolution dialog with batch options (Overwrite All, Overwrite Older, Skip All, Rename All) and full path visibility.
- Support for Windows Long Paths (Unicode `\\?\`) in direct I/O operations for filenames exceeding 260 characters.
- Interactive TUI Plugins Manager (`F11`) with tabbed browsing, real-time registry search, background installation, update management, and remote blocklist filtering.
- Dedicated TUI Developer Tools tab under the Plugins Manager featuring an interactive plugin initialization wizard, lint auditing, dynamic packaging, and test harness execution.
- Command-line interface additions for plugin management (`pairee plugin check-updates`, `update`, and multi-plugin installation).
- Persistent transfer folder history (`transfer_history.toml`) saving recent source and destination paths.

### Changed

- Pressing Enter on a file now opens it directly in Pairee's native viewer (text, image, or hex). External editor execution on Enter is now optional via the `enter_use_external` setting.
- Replaced the translation backend with a portable, symmetric TOML translation engine (`lang/en.toml`, `lang/es.toml`) with local override support.

### Removed

- Removed the obsolete horizontal transfer queue tab in favor of the new vertical jobs sidebar.

### Improved

- Improved disk free space checking across platforms before starting file transfers.
- Optimized TUI rendering performance during large-scale file transfers using a sliding display window and log cap.
- Enhanced search experience in the Plugins Manager with instant background filtering as you type and keyboard navigation support.
- Added dynamic color coding in the Transfer Panel to clearly distinguish job statuses (green for completed, yellow for paused, red for cancelled or failed).
- Updated help menu (`F1`) to dynamically load localized documentation files (`help/<locale>.md`).
- Centralized and localized all remaining hardcoded user-facing strings across application dialogs, menus, and editor screens in English and Spanish.

### Fixed

- Resolved application startup crash (`STATUS_DLL_NOT_FOUND`) on clean Windows installations.
- Fixed an issue where cancelling a background transfer job could freeze or leave the engine in an un-restartable state.
- Fixed directory deletion failures caused by leftover empty file description files (`descript.ion`).
- Fixed text entry and `Tab` key focus traps inside the Plugins Manager search input.
- Fixed visual display artifacts and text overflow in the TUI Transfer Panel and Developer Console.
- Fixed plugin packaging validation and skeleton generator fallbacks when operating offline.
- Hardened CLI system execution against command injection vulnerabilities.

---

## [v0.6.1] - 2026-06-27

### Added

- A rule in `.agents/AGENTS.md` to enforce checking and running workspace customization skills automatically.
- WinGet installation helper submenu to `run.bat` and `run.sh` for auto-detecting, forcing architecture installs (x64/arm64), upgrading, and uninstalling Pairee.
- Comprehensive `docs/winget-submission-guide.md` documenting the manual first-time submission, PR troubleshooting, and GitHub Actions release automation.
- Detailed `docs/technical/microsoft-store-publishing.md` explaining how to package and publish Pairee to the Microsoft Store as an MSIX package without a paid certificate.
- Microsoft Store (MSIX) Developer Menu submenu in `run.bat` and `run.sh` for local packaging, test certificate generation, signing, and installation of MSIX packages.
- MSIX manifest template (`AppxManifest.xml`) and asset placeholders under `manifests/msix/`.
- Automatic MSIX packaging and version bumping for Windows targets integrated into the `.github/workflows/release.yml` release workflow.
- Desktop shortcut creation option and Windows Control Panel uninstallation icon support in the Inno Setup installer script.
- Custom Windows resource compilation (`manifests/windows/pairee.rc`) to embed the new multi-resolution icon (`pairee.ico`) directly inside the built `pairee.exe` executable.
- Linux desktop launcher entry (`manifests/linux/pairee.desktop`) and SVG/PNG app icon packaging in `Cargo.toml` for Debian and RPM packages.

### Changed

- Updated local WinGet package manifests for v0.6.0: corrected the license to `GPLv3`, added the `arm64` installer architecture details with valid SHA-256 hashes, and added the Spanish (`es-ES`) translation locale.
- Configured Windows targets (MSVC) in Cargo to statically link the C runtime library (CRT), eliminating runtime dependencies on `VCRUNTIME140.dll`.

### Improved

- Enlarged the self-update popup, added line wrapping for release notes, styled markdown headers, and implemented vertical scrolling with a scrollbar.
- Cached the installation method detection using `OnceLock` to prevent TUI thread freezes during self-update rendering and activation.

### Fixed

- Output duplication in `scripts/extract_changelog.sh` that caused duplicated release descriptions on GitHub releases.
- WinGet validation error (STATUS_DLL_NOT_FOUND) resolved by adding VC++ Redistributable package dependencies in the manifest.
- Syntax errors and rendering bugs in `run.bat` helper script resolved.

---

## [v0.6.0] - 2026-06-26

### Added

- Process name filtering in the task list dialog with live list reordering and deactivated color styling for non-matching entries.
- Interactive "About" dialog (accessible via options menu or shortcut) displaying license, project details, and dependencies with scrolling support.
- Automated version bumping and release note extraction scripts to automate release steps.
- Dynamic build-time metadata tracking (target platform, Git commit hash, build profile) integrated into the binary using a new `build.rs` script.
- Structured GitHub issue templates (bug reports, feature requests) and config templates to standardize community feedback.
- Community health documents including `CODE_OF_CONDUCT.md` and `CONTRIBUTING.md`.
- Workspace customization folder `.agents/` with automated AI skills (`localize-helper`, `settings-helper`, `changelog-helper`) and guidelines `AGENTS.md`.
- Parameterized `Dockerfile.namespace` for containerized compiling and testing in namespace environments.
- GitHub Actions validation workflow (`check.yml`) to automatically test code, formatting, and lints on pull requests.

### Changed

- Decoupled and modularized individual popup prompt rendering logic into dedicated files.
- Consolidated and moved workspace AI instructions from root `agents.md` to `.agents/AGENTS.md`.

### Fixed

- MkDir dialog: typed characters now immediately reflect in the input field.
- Rename/Move dialog: `to` input field is no longer empty and accepts text; first button now shows the correct `Rename` label.
- Copy dialog: destination `to` path is now correctly pre-filled.
- Update popup: `Esc` now dismisses the download progress dialog and no longer locks the UI.

### Improved

- All dialog popups now use fixed-height layouts, preventing input fields, checkboxes, and buttons from being cut off in standard terminal sizes (80×24).

---

## [v0.5.1] - 2026-06-25

### Added

- Cross-platform installation detection: Pairee detects how it was installed (installer, portable, package manager) and issues the appropriate upgrade command.
- Terminal key diagnostics tool for debugging input event handling.
- User menu system: users can now define custom menus with their own commands.
- Expanded panel view modes: additional display options with custom descriptions and file metadata.

### Changed

- Modularized file operation prompt UIs: each prompt type now lives in its own module under `src/ui/popup/prompts/file_ops/`.
- Modularized menu, popup, screen input handler, and main app loop into sub-modules for improved maintainability.
- CI: bumped `actions/checkout` to v7 and `action-gh-release` to v3.

---

## [v0.5.0] - 2026-06-25

### Added

- Automated self-update system: Pairee checks for new releases on GitHub, downloads, and installs updates with a progress UI.
- Comprehensive English and Spanish user documentation covering keyboard shortcuts, SSH/SFTP, Git integration, and configuration.

### Changed

- Filesystem deletion is now recursive with elevated operations support.
- Interactive configuration dialog management added.

---

## [v0.4.1] - 2026-06-24

### Added

- Configuration dialog system with interactive settings management UI.
- User-defined menus with custom shell commands and process restart support.
- Sort mode menu with configurable sort actions.
- Multiple key bindings support for a single custom action (comma-separated).
- Integrated Git workflow: repository status, log viewer, commit management, and dedicated UI panels.

### Changed

- Pre-flight Git authentication checks added to version bump scripts to prevent failed pushes.
- Help documentation UI redesigned with a split-pane layout, scrollbar, and improved keyboard navigation.
- Cross-platform elevated privilege handling refactored for filesystem operations.
- Dependencies bumped to v0.4.0 baseline.

---

## [v0.3.2] - 2026-06-17

### Added

- SSH connection presets with navigation and management support in the connection popup.
- SSH disconnect functionality with a menu option.
- Multiple panel rendering modes for the file explorer.
- Background file copy worker with progress tracking and admin privilege escalation support.

### Fixed

- `ssh2` dependency restricted to correct platform-specific targets; vendored OpenSSL enabled for non-Windows builds.

### Changed

- Filesystem operation error messages are now localized.
- File system operations refactored into dedicated service modules (`delete`, `mkdir`, `rename_move`).
- Resource and localization path resolution enhanced with recursive directory searching.
- Documentation directory added to all installer configurations.

---

## [v0.2.2] - 2026-06-15

### Added

- Filesystem operations with interactive user confirmation dialogs and progress tracking.
- File operation dialogs: rename/move, copy, delete, link, wipe, compress.
- Confirmation dialogs and modular file system operations logic.
- Localization system for all user-facing strings.

---

## [v0.2.1] - 2026-06-15

### Added

- Editor and viewer input handling with file operation integrations.
- Core application state management with modular initialization.
- UI prompts for help, file operations, and localized configuration management.
- System helper module for process management, drive enumeration, bookmarks, and tree navigation.

---

## [v0.2.0] - 2026-06-11

### Added

- GitHub Actions workflow for multi-platform binary releases (Linux GNU, Linux musl, Windows x64/arm64).
- Extensible keybinding resolver and registry system for mapping application commands.
- X11 modifier polling and input handling modules.
- Localization support infrastructure.

---

## [v0.1.7] - 2026-06-11

### Added

- Initial dual-panel TUI file manager core with `ratatui` + `crossterm`.
- Basic directory listing, navigation, and focus management.
- Application event loop with resize handling.
- Configuration loading from TOML files.
- Theme system with color and style definitions.

---

## [v0.1.6] - 2026-06-10

### Fixed

- `cargo-deb` path validation errors.
- Inno Setup `iscc.exe` argument translation on Windows CI runner.
- Cross-compilation pipeline errors for musl targets.

---

## [v0.1.2] - 2026-06-10

### Added

- Automated CI/CD release pipeline with version bumping scripts.
- Inno Setup installer configuration for Windows.
- `cargo-deb` and `cargo-generate-rpm` packaging for Linux.
- Version bump scripts (`bump_version.ps1` / `bump_version.sh`).

---

## [v0.1.1] - 2026-06-10

### Added

- Initial project skeleton with `main.rs` entry point and module layout.
- `Cargo.toml` with core dependencies: `ratatui`, `crossterm`, `tokio`, `serde`, `directories`, `anyhow`, `thiserror`, `log`, `simplelog`.

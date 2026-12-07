## [Unreleased]

### Added

### Improved

- Self-update: the dialog shows each phase of the update (download in MB with a percentage even when the server sends no size, then checksum and signature verification, then install), and a failed check says why. Closing the dialog while an update runs no longer hides it: the update badge or "Check for updates" reopens it with its progress.

### Changed

### Deprecated

### Removed

### Fixed

- Self-update: "Checking for updates..." and "Downloading..." no longer freeze until a key is pressed. The result of the check and the download progress now repaint as they arrive.
- Terminals with the kitty keyboard protocol (kitty, WezTerm, Ghostty, foot, recent Alacritty): capital letters and the symbols typed with Shift (`A`, `_`, `:`, `!`, `~`...) reach the command line, the editor and every text box again, and Caps Lock works.
- Terminals without the kitty keyboard protocol: the Norton keys redo with `Ctrl+Alt+Y` too, since those terminals send `Alt+Shift+Backspace` as `Alt+Backspace`, and the F-key bar no longer stays on the Shift or Alt row after a capital letter or an `Alt` shortcut.
- Menu bar (F9): each entry of a menu has its own underlined letter in English and Spanish. The letter of *Redo* opened *Delete*; a letter that a translation still repeats now moves between those entries instead of running the first one.
- Menu bar (F9): the drop-downs are as wide as their longest entry, so shortcuts such as `Ctrl+F12` and `Ctrl+Alt+R` are no longer cut (a cut `Ctrl+F12` read as `Ctrl+F1`), and a drop-down at the right edge moves left to fit.
- File attributes (Ctrl+A): saving no longer makes the file writable by everyone (`600` became `622`, `644` became `666`). The typed mode is applied exactly, and the read-only flag changes the mode only when it is toggled.
- Create folder (F7): an error says what went wrong (for example that the folder already exists) instead of always "Permission denied", retrying as administrator is offered only when the system denies access, and a nested path such as `a/b/c` creates every missing folder (undo removes them one at a time).
- Copy and move (F5, F6): copied folders keep the modification time of the original folders, like the files in them, when keeping times is on. Folders that were already at the destination keep their own.
- Editor (F4): a file you may write is saved even when its folder is read-only (it is rewritten in place, as other editors do), and a failed save says why (for example "Permission denied").
- ZIP archives: entry times are read and written in local time, as other zip tools do, so they no longer show shifted by the time zone. An entry's extended (UTC) time is used when it has one, compressing (Shift+F1) keeps each file's time and permissions instead of storing the time of compression, and files extracted from an archive keep their time.
- Print file (Alt+F5, Files menu): prints the selected files, or the one under the cursor, with `lp` or `lpr` (macOS and Linux) or the program registered to print them (Windows), and always says what happened: sent, the print command's error, or that no print command is installed. It did nothing before.
- Git panel › Log › create tag (`t`): the prompt names the selected commit (`Enter tag name for commit '81797c4':`) instead of a literal `'{}'`.
- Git panel: the "Confirm Git Action" dialog wraps its message and grows to fit it, so the warnings at the end of long confirmations (abort merge, reset, discard, delete branch, rebase...) are no longer cut off.
- Git panel and Transfer Engine: the key help at the bottom wraps onto more lines instead of being cut, so the Git *Status* tab shows `[f] Fetch  [l] Pull  [u] Push` and the Transfer Engine shows `[Esc] Minimize`.
- Git: the author name and e-mail set in Settings › Git are used for every commit Pairee makes, not only the commit dialog: merges (also from a pull), reverts, stashes and annotated tags are made by that identity, and cherry-picks and rebases keep their authors and are committed by it.
- Clipboard on X11 (and Wayland through Xwayland) without a clipboard manager: copied text (commit hashes, file names and paths, editor selections...) can be pasted in other programs. Pairee keeps serving it until another program copies something, and hands it to the clipboard manager, if one runs, when it exits. Before, the text was dropped right after "Copied to clipboard" was shown.
- Task list (Ctrl+W): ending (`Del`, `k`) or restarting (`r`) a process asks first, naming it and its PID. Enter asks it to end (SIGTERM, so it can clean up) and `F` forces it (SIGKILL); before, both sent SIGKILL at once. Only a row the filter shows can be picked: with a filter that matches nothing, nothing is selected (before, the keys acted on a hidden row, such as PID 1). A restarted process runs detached from Pairee, so its output no longer garbles the screen and it outlives Pairee.
- File associations (Enter with *Use external command when opening files with Enter*): the program no longer runs on top of the interface. A rule marked as a terminal program (`T` in the associations editor, the new *Terminal* column) gets the terminal as the command line does: the interface is suspended while it runs and repainted after it. Any other program starts detached, with no terminal, so its output no longer appears over the panels and it cannot read Pairee's keys; it is no longer left a zombie, and one that cannot start is reported.
- Closing the terminal window while Pairee runs ends it quietly, as `SIGHUP` should: it no longer panics on the way out (writing to the closed terminal) and no longer sends a false "fatal" error report when error reports are on. A terminal lost while drawing or reading keys also ends Pairee normally, with the session saved.
- Plugins: results that arrive in the background repaint the screen at once. The Plugin Manager no longer stays on "Loading registry index…" (and its spinner turns), plugin notifications and dialogs appear when they are sent, and Developer Tools progress and results show as they come, instead of waiting for a key press. The end of a transfer and a copy conflict also repaint at once.
- Panels: the status and totals lines under each panel are painted in the panel colors across their whole width, not only behind their text (visible with the `classic_blue` theme). `classic_blue` dialogs are now dark navy with white text, so their titles, hotkeys, section headings and messages are readable (on the light gray background they were nearly invisible), and the theme selector reads "Theme: < … >" instead of "Theme:: < … >".
- Settings › Panel › *Allow reverse sort modes* does what it says: when on, choosing the sort mode a panel already uses again (`Ctrl+F3`...`Ctrl+F11` or the *Sort by* menu) reverses the order. Before, the box edited the saved sort direction, which *Save setup* and the restored session overwrote, so it seemed to do nothing. It is off by default, which keeps the previous behaviour.
- Compare folders: the results list can be walked with the arrows, `PgUp` / `PgDn`, `Home` / `End` and the mouse wheel, and shows a scrollbar, so results that do not fit in the window can be reviewed. Before, the cursor stayed on the first row.
- Panel filter (Commands › File panel filter, `Ctrl+Alt+I`): the mask hides only files, so folders stay listed and can still be opened, and the panel title shows the active filter (`[filter: *.jpg]`) in every folder it applies to, so a filtered panel no longer looks empty. The prompt text is no longer cut.
- S3: creating a folder (F7) and uploading an empty file work on AWS S3, MinIO and other stores that require a length. Requests without a body (folder markers, empty files, renames, starting a large upload) now send `Content-Length: 0` instead of failing with "HTTP 411 Length Required".
- SFTP: symbolic links show as what they point to, as on local panels. A link to a folder (such as `/bin` → `usr/bin` on modern Linux servers) lists and opens as a folder with `Enter`, a link to a file shows the file's size and date, and a broken link stays a link. Before, every link looked like a file of a few bytes and `Enter` opened the viewer with an error.

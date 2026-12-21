# Pairee Features Reference Manual

This manual provides a detailed description of the core interactive features, utilities, and integrations available in **Pairee**.

`F1` opens this help where you are: in the viewer, the editor or a terminal screen it shows their section, and over a dialog (copy, search, the Git panel, the settings...) the page or section about it; `Esc` returns to the dialog. On the panels it opens the list of pages.

Successes (a commit, a saved setup, a copied path...) are reported by a short message in the bottom-right corner that goes away by itself after a few seconds, without a box to close.

---

## 🖥️ 1. Panel Views & Custom Layouts

Pairee utilizes a classic dual-panel layout for folder navigation and file management, designed to keep both directories visible side-by-side.

### 1.1 Panel Display Modes
You can configure each panel independently to display files using different detail levels:
* **Brief:** Displays file names only across multiple columns. Ideal for navigating directories with thousands of files.
* **Medium:** Lists name, extension and size.
* **Full:** Name, size and modification date.
* **Detailed:** Name, permissions (`rwx`), owner and size.
* **Wide:** Broad name listing with minimal details.
* **Descriptions:** Renders file name along with description details loaded from `Descript.ion` lists.
* **FileOwners:** Lists files with their owner (Linux and macOS).
* **FileLinks:** Lists files with hardlink count columns.
* **AltFull:** The same columns as Full.

In every view a mark before the name tells what an entry is: `/` a folder, `~` a symbolic link to a folder, `@` a symbolic link to a file and `!` a broken link (its target is missing; local and SFTP panels), which is also shown in the error color. On local panels `|` marks a named pipe (FIFO), `=` a socket and `#` a device, as `ls -F` does (*Mark pipes, sockets and devices* in **Settings → Panel**). `Enter` or `F3` on a broken link says so in an error box instead of opening the viewer. With *Files highlighting* on, archives (`.zip`, `.7z`, `.rar`, `.tar`, `.gz`, `.tgz`, `.tar.xz`, `.tbz2`, `.zst`...) are colored alike.

### 1.2 Panel Visibility & Swapping
* **Toggle Left/Right Panel:** Individually show or hide the left or right panels to focus on a single directory path.
* **Toggle Both Panels** (`Ctrl+O`): Hides both panels and shows, as Far's user screen, what the last command run on a terminal screen printed, under *Output of: command*, even after its screen closed (and still filling while it runs). The same key brings the panels back. *Show the last command's output behind hidden panels* (**Settings → Panel**) turns the output off, leaving the area empty.
* **Swap Panels:** Instantly swap the paths of the left and right panels.
* **File information** (*Info panel* in the Left / Right menu; `Ctrl+L` in Norton, `K` in Neovim, `i` in yazi): the name, type (file, folder, link, pipe, socket or device), size, date (written as the panel writes it), path and, on the local disk, permissions, owner and group of the entry under the cursor, then the totals of the folder and the free space of its disk. It takes the place of the passive panel, as in Far, and follows the cursor; the same key hides it, and the quick view (`Ctrl+Q`) replaces it. With *File information in the passive panel* off (**Settings → Panel**) it opens as a window instead, closed by the same key, `Enter`, `Esc` or a click outside it.
* **Navigation History:** Displays a popup listing recently visited directories. Select a row and press `Enter` to jump directly.
* **Directory Hotlist:** A custom bookmarks list for adding, deleting, and selecting your most visited folders.

### 1.3 Folder Tabs
* **Tabs per panel:** each panel keeps its own list of tabs; every tab remembers its folder (local, SFTP or inside an archive), cursor, selection, view mode, sort order, filter and folder sizes. New tabs open next to the current one on the same folder (`Ctrl+Alt+T` in Norton, `Ctrl+T` in Standard), or on the folder under the cursor (`Ctrl+Alt+O` in Norton, `Alt+O` in Standard).
* **Tab bar:** shown above a panel with more than one tab (or always, see **Options → Configuration → Panel**). Titles are the folder name (`host:folder` on SFTP panels), shortened with `…` when space is short, numbered for `Alt+1` … `Alt+9`. Click to switch, middle-click to close.
* **Background loading:** a tab keeps loading while you look at another one; its listing lands in that tab, never in the one on screen.
* **Locked tabs:** **Left/Right → Tabs → Lock tab** pins a tab to its folder; entering another folder from it opens a new tab instead, and closing it (**Close tab**, `Ctrl+Alt+W` in Norton, or a middle click on it) asks first. **Rename tab** gives a tab a fixed title.
* **Swap Panels** (`Ctrl+U`) exchanges the panels together with their tabs.

### 1.4 Automatic Refresh
* Panels follow changes made by other programs: the folder of each side's active tab is watched (native notifications, non-recursive) and reread in the background, without the "Loading…" title, keeping cursor and selection. Git badges and computed folder sizes of changed folders are updated too.
* Bursts are coalesced: a quarter of a second of quiet, or at most about two seconds during a long copy, gives one reread.
* Network shares, WSL paths and folders that cannot be watched are polled instead (**Poll interval for network folders**). SFTP folders are polled over the connection only with **Also poll SFTP panel folders** (every 30 s by default); archive panels and folders above **Disable automatic panel update if object count exceeds** are not refreshed automatically.
* Turn it off with **Options → Configuration → Panel → Refresh panels automatically when folders change**.
* **Refresh** (`Ctrl+R`; `Ctrl+L` in the Neovim and yazi presets) rereads both panels at once and also clears and repaints the whole screen, so whatever an external program left on it is gone. **Reread panel** (Left / Right menu) only rereads.

### 1.5 Mouse
Wherever the terminal reports the mouse (see **Mouse** in the Interface settings), everything the keyboard does is also a click away:
* **Panels:** a click focuses the panel and moves the cursor, a double click opens. `Ctrl`+click tags one entry, `Shift`+click tags from the cursor to the entry. A right click tags (dragging with the right button tags a range), or opens the context menu if **Right click on a file** says so. Column titles sort (click again to reverse). The folder title opens the folder history; a right click on it chooses a drive. The wheel moves the cursor of the panel under the pointer.
* **Drag and drop:** drag files (the tagged ones, if you grab a tagged row) onto the other panel, a folder, `..`, a tab or the command line. A label next to the pointer says what goes where; holding the pointer on the first or last row of a panel scrolls its list. Dropping copies; hold `Shift` when you let go to move. The usual Copy / Move dialog opens (or the job starts directly when its confirmation is off), so filters, conflicts, the queue and SFTP work as with `F5` / `F6`. Any key cancels a drag. Files dropped from the system file manager onto the terminal arrive as text: their paths go to the command line.
* **Border between the panels:** drag it to give one panel more room; a double click splits them evenly again (also the `panel_split_grow`, `panel_split_shrink` and `panel_split_reset` actions).
* **Bars:** the menu titles open their menus, the items run, hovering moves the highlight and opens submenus. When the menu bar is hidden, pointing at the top row shows it. The function-key bar presses its key (with the modifiers it shows), the command line takes the focus, the transfer bar opens the transfer panel and the update badge opens the update dialog. Tabs: click to switch, middle click to close.
* **Dialogs:** buttons, lists, check boxes, choices, tabs and text fields (the click places the cursor) all react; a double click on a list row is Enter and the wheel scrolls lists. Drag a dialog by its top border to move it (double click: back to the centre); dialogs whose content flows (help, lists, Git, transfer panel...) also resize by their bottom-right corner. A click outside closes menus, lists and information windows, never a dialog where you were typing or deciding something.
* **Viewer and editor:** the wheel scrolls (also without the scrollbar); in the editor, click places the cursor and dragging selects (`Alt` + drag selects a block).

---

## 📂 2. File System Operations

File operations in Pairee are asynchronous, running on a background worker queue (`tokio`) to ensure the user interface remains completely responsive.

### 2.1 Bulk Selection & Tagging
* Tag files by pressing `Insert` or `Space` on an item. The cursor automatically moves down. On a folder this also measures its size (see **Folder sizes** below).
* Use `+` (Keypad) to tag files using wildcard patterns (e.g. `*.rs` or `temp_*`).
* Use `-` (Keypad) to untag files using wildcard patterns.
* Use `*` (Keypad) to invert the selection state of the entire panel.
* **File Panel Filter:** Apply an active glob filter (e.g., `*.rs`) to restrict the files shown in the current panel. Folders stay visible so you can keep navigating, the filter stays on in every folder the panel opens (and in the saved session), and the panel title shows it, e.g. `[filter: *.rs]`. Apply an empty mask to show everything again.
* **Quick filter** (`Ctrl+Alt+F` in Norton, `f` in yazi, `Space /` in Neovim; also in the user menu): type part of a name and, as you type, the entries that contain it (any case) move to the top while the others stay listed but dimmed, so nothing is hidden and the cursor can still reach every file. The panel title shows it, e.g. `[quick: rep]`. `Enter` keeps it while you work in the folder; `Esc` in its prompt clears it (also one kept earlier), and leaving the folder drops it.

<!-- help:copy -->
### 2.2 Copy & Move/Rename
* **Background Processing:** Both copy and move tasks run asynchronously, showing real-time progress bars, byte transfer counts, file names, and percentages.
* **Overwrite Resolution:** If a file exists at the target path, the *Already existing files* option decides: Ask, Overwrite, Skip, Overwrite older or Rename. With Ask, a dialog offers `o` overwrite, `a` overwrite older, `s` skip and `r` rename copy (the incoming file gets a free name), uppercase for all the files, and `x` to cancel the job. When both files hold the same data (same size and modification time, or the same hash when *Verify* is on and the files are up to 64 MiB) the dialog says so and offers `i` *Skip identical*: this file and every later identical one are skipped without asking, while the others are still asked about.
* **Tags:** When the job ends, the entries it copied or moved are no longer tagged; the ones that failed or were skipped stay tagged, so they can be tried again.
* **Symbolic Links Options:**
  - *Copy link:* Copies the symlink pointer itself.
  - *Copy target:* Resolves the symlink and copies the target data.
  - *Skip links:* Leaves links out.

<!-- help:multi-rename -->
### 2.2.1 Multi-Rename Tool
Press `Ctrl+Shift+F6` (`Ctrl+Shift+M` in the Standard preset; or **Files → Multi-Rename**) to rename every selected item (or the one under the cursor) in one go. The dialog shows a live preview table (old name, new name, status) that updates while you type; nothing is renamed until you press **Rename**.
* **Name and extension masks:** `[N]` name without extension, `[N2-5]` characters 2 to 5, `[N3]` the 3rd character, `[N2-]` from the 2nd to the end, `[N2,3]` 3 characters from the 2nd, `[E]` extension (same ranges), `[P]` parent folder name, `[C]` counter, `[Y]` `[M]` `[D]` `[h]` `[m]` `[s]` modification date and time. Any other text is copied as is; an empty extension mask drops the dot.
* **Counter:** start value, step (may be negative) and minimum number of digits (zero-padded).
* **Search & replace:** applied to the whole new name; plain text by default, or a regular expression (`$1`, `${name}` in the replacement) when *Regular expression* is ticked. *Ignore case* works for both.
* **Case:** unchanged, lower case, UPPER CASE or Title Case, applied last.
* **Conflict detection:** rows with an empty name, characters the filesystem refuses (`<>:"/\|?*`, reserved names such as `CON` on Windows), duplicate names or names of other files in the folder are shown in red, and **Rename** stays disabled until they are fixed.
* **Safe execution:** renames are ordered so no file is overwritten; swaps and cycles (`a → b`, `b → a`) go through a temporary name. If a rename fails, the ones already done are undone. Works on local and SSH/SFTP panels.

<!-- help:delete -->
### 2.3 Secure Wipe & Deletion
* **Normal Delete:** Moves files/folders to the system recycle bin or deletes them permanently depending on your settings (*Delete to Recycle Bin* in Settings › System, on by default). The confirmation says which: *Move … to the trash?* or *Permanently delete …? This cannot be undone.*
* **Secure Wipe:** Overwrites the file's content several times with fixed patterns (0x00, 0xFF, 0x55 and zeros) before removing it, which makes recovery much harder; on SSDs it cannot be guaranteed.

### 2.4 Creating Links
* Easily create symbolic links or hard links mapping a source file or directory to a specific destination path.

### 2.4.0 File Attributes
* **Attributes** (`Ctrl+A`) shows the name, path, size, owner, group, number of links and the modification, last access and creation dates of the entry under the cursor. Below them are the read-only flag and, where permissions exist (Linux, macOS, SFTP), a grid of boxes: read, write and execute for the owner, the group and others, then setuid, setgid and sticky. The arrows move between the flag and the boxes, `Space` (or a click) toggles the one under the cursor and `r` always toggles the flag. The octal mode under the grid follows the boxes, and typing a whole mode (`0`-`7`, three or four digits) moves the boxes too. `Enter` saves, `Esc` closes without changes.

### 2.4.1 Undo and Redo of File Operations
`Alt+Backspace` (`Ctrl+Z` in Standard, `u` in Neovim; or **Files → Undo**) reverses the last file operation and `Alt+Shift+Backspace` or `Ctrl+Alt+Y` (`Ctrl+Y` in Standard, `Ctrl+R` in Neovim; or **Files → Redo**) repeats it. The menu shows what will be reversed, e.g. *Undo: Move (3 items)*. Pairee keeps the last 50 operations of the session in memory.
* **What can be undone:** rename and multi-rename (also on SSH/SFTP panels), move (`F6`, same or another drive), copy (the new copies are deleted; a copy that overwrote an existing file is never deleted), make folder, create link, and send to trash (the items are restored from the Recycle Bin / trash on Windows and Linux).
* **What cannot:** permanent delete, secure wipe, copy/move/delete on SSH panels, and sending to the trash on macOS. The journal still lists them; undoing one tells you so and removes it from the history.
* **Safety checks:** before anything runs, a confirmation lists the entries that will be reversed. Each one is checked first: the file must still exist with the same size and date, and its original location must be free. Entries that changed are listed as skipped and left alone; nothing is ever overwritten. Undo and redo run through the same paths as the original operation (Transfer Engine jobs, the rename executor), so progress, cancel and the job log work as usual.

### 2.5 Elevated Privilege Support (Sudo / Admin)
* When a filesystem operation (create folder, rename, permanent delete, copy, move, and on Linux and macOS the permissions set with `Ctrl+A`) is refused by the system for lack of permission, Pairee offers to retry it with administrative privileges (`Enter`) or to leave it (`Esc`); with *Request administrator rights: For modification* on (Options → System) it retries at once without asking. Other errors (a name that exists, a full disk...) only say what went wrong. It executes the action using an elevated helper process (Pairee itself, run with `sudo` on Linux and macOS or with a UAC prompt on Windows) without needing to restart the application; when `sudo` still remembers your password, nothing is asked and the screen is not interrupted. A copy or move retries only the files the system refused, and only when you may read them; the error names the path that refused the file (the destination when it could not be written there).
* **Deleting what you may not delete:** a delete that the system refuses says how many items were left, the first refused path and why (for example `Permission denied`). A permanent delete on the local disk then offers to delete what is left with administrator rights (`Enter`) or to leave it (`Esc`). An item whose folder does not let it be removed (a read-only folder, or one that belongs to root) is refused as a whole before anything inside it is touched, so it is never left half empty. Sending to the trash cannot be elevated (it would go to root's trash): the message says why it failed, and a permanent delete (`Shift+Delete` in most keymaps) can then be retried as administrator.
* **Reading folders as administrator (Linux and macOS):** with *Request administrator rights: For reading* on (Options → System), entering a folder you may not read offers to read it with `sudo` (`Enter`; `Esc` stays where you were). `sudo` asks for your password on the terminal while Pairee steps aside, and Pairee comes back painted in full. Later rereads of the folder use the credentials `sudo` keeps for a while (15 minutes by default) and never ask on their own: once they expire, an automatic reread keeps what the panel shows, and entering the folder or `Ctrl+R` asks again. The folder is listed by Pairee itself running as root, so only `sudo` is needed (no `python3` or other tools). If `sudo` is set to ask every time (`timestamp_timeout = 0`), reading as administrator cannot work: Pairee says so; run `sudo pairee` instead.
* **Viewing files as administrator (Linux and macOS):** with the same setting on, `F3` on a local file you may not read (or one inside such a folder) offers to read it with `sudo` the same way; the viewer then shows it read-only, with *Read as administrator* in its status line (files over 64 MiB show their first 64 MiB). While `sudo` remembers the password the file opens straight away. The editor does not edit such files.
* **Running Pairee itself with `sudo` (Linux and macOS):** `sudo pairee` works on its own settings: root keeps its configuration, log, session and plugin data in its own home (`/root/.config/FittyAr/Pairee` and so on on Linux), whatever `HOME` and `XDG_*` say, so `sudo -E` never writes root-owned files into your folders or loads your plugins. Plugins always run in Secure Mode as root and a self-update is refused unless root owns the program (update your own copy without sudo). The Linux installer makes the `sudo pairee` command available (see the README).

---

## 🔍 3. Search, Viewer, & Editor

<!-- help:search -->
### 3.1 Advanced Search
* **Folder:** The dialog starts on the active panel's folder; move up to the *Search folder* field to search another one (`~` is your home folder, and a relative path is read from the panel's folder).
* **Filters:** Search folders recursively using wildcard name masks (e.g., `*.toml`, `src*`).
* **Content Search:** Search for specific text strings inside files, in any encoding.
* **Results:** Each match is named by its path below the folder searched, and a content search also shows the first matching line with its number (*sub/notes.txt  2: the needle line*). The title says what was searched.
* **Result Navigation:** `Enter` closes the search and jumps to the file in the active panel. `F3` views and `F4` edits the selected file; the results are there again when the viewer or the editor is closed. `P` lists every result in the active panel (*[search results]* in its title), where they can be copied, moved, deleted or viewed like any files; leaving the folder ends the list.

<!-- help:viewer -->
### 3.2 Internal Viewer & Quick View
* **Viewer Modes:** Toggle between plain Text mode and Hex Dump mode.
* **Hex Dump View:** Displays offsets, hex values, and ASCII representation side-by-side. Excellent for inspecting binary files.
* **Viewer Search:** Press `F7` inside the viewer to search for text strings. `Enter` searches and closes the dialog, so the match is shown, or *Not found* in the status line; `F3` goes to the next match and `Shift+F3` to the previous one (`n` / `N` in the Neovim and yazi presets), and `F3` before any search opens the dialog. The search runs in the background over the whole file (progress in the status line, `Esc` cancels). The status line names the cursor line (*Line 12 of 3400*), and in hex mode the bytes on screen (*Offset 0x100–0x2FF of 4 KiB*); `End` there shows a full last screen.
* **Syntax highlighting:** Source files are colored by language in text mode, like in the editor.
* **Large Files:** Files are read page by page with a line index built in the background, so multi-gigabyte files open instantly with bounded memory.
* **Encodings:** The encoding is detected (byte-order mark, UTF-16, UTF-8, legacy code pages such as Windows-1252 or Shift-JIS) and shown in the status line; `F8` switches it manually.
* **Quick View:** Instantly displays a preview of the highlighted file in the opposite panel. Supports text file previews (first 256 KiB, in the detected encoding) and archive metadata listing.

<!-- help:editor -->
### 3.3 Built-in Editor
* All editing happens in the built-in editor (`F4`); Pairee never launches an external editor.
* Undo/redo (`Ctrl+Z` / `Ctrl+Y`), save and save as (`Shift+F2`).
* **Find and replace** (`F7` / `Ctrl+F`, `Ctrl+F7` / `Ctrl+H`): case sensitive, whole words, regular expressions (with `$1` groups in the replacement), backward search and wrap around. `F3` / `Shift+F7` find the next match, `Alt+F7` / `Shift+F3` the previous one; **Replace** goes match by match and **All** replaces every match as one undo step. The matches on screen are highlighted, and earlier patterns come back with `Ctrl+Up` / `Ctrl+Down`.
* **Syntax highlighting** for the languages of Sublime Text's default grammars (Rust, C/C++, Python, JavaScript, HTML, Markdown, JSON, YAML, shell and many more), in the theme's colors. Only the lines on screen are processed, so large files stay fast; it can be turned off, and files above a size limit open without it.
* Selection with `Shift` + movement keys or the mouse, vertical block selection with `Alt+Shift` + arrows (or `Ctrl+B` block mode and `Shift` + arrows, for Windows Terminal), and copy / cut / paste (`Ctrl+C` / `Ctrl+X` / `Ctrl+V`) through the system clipboard, with an internal clipboard when none is available.
* Keeps line endings (LF/CRLF), the final newline and the byte-order mark; honors the tab size, tab expansion, auto indent and line number settings.
* Files in other encodings (Windows-1252, ISO-8859-x, Shift-JIS, UTF-16...) are edited in the encoding the viewer detects, which the status line names, and saved back in it. A file is refused only when it is binary or its encoding would not save it back byte for byte; a character the encoding cannot store is not saved (the error names it) instead of being written as something else.
* Warns about or locks read-only files, and asks before overwriting a file that another program changed.
* Leaving the editor with unsaved changes asks what to do: `Enter` (or `S`) saves and closes, `D` discards the changes, `Esc` goes back to the editor.

---

<!-- help:screens -->
## 🛠️ 4. In-App Screen Management (Multitasking)

Pairee features a robust multitasking screens architecture. You can spawn several work environments concurrently (e.g., editing one file, viewing another, running a terminal execution, and browsing file panels).

* **Screens List Overlay:** View a list of all active open screens. The active screen is marked with an asterisk (`*`).
* **Suspend/Resume Popups:** Switching screens preserves the state of active popup dialogues. For example, if you are midway through a copy prompt dialog, you can open the Screens Menu, check another file in the Editor, and switch back to resume the copy prompt dialog exactly where you left off.
* **Cycle Shortcuts:** Use hotkeys to cycle forward or backward through your open screen contexts without opening the menu.
* **Terminal Screens:** A command typed on the command line runs on its own terminal screen inside Pairee's layout (the menu, screens and function-key bars stay): locally, or on the server of an SSH panel. The screen is an emulated terminal, so interactive programs (`vim`, `top`, a `sudo su` shell) work there. Keys you type go to the running program; `Alt+O` brings the panels back while it keeps running (`Ctrl+Tab` or the Screens list, `F12`, return to it), `F8` stops it, `F10` (or the `[×]` box, or `Delete` in the Screens list) closes the screen, and `Shift+Up/Down`, `Shift+PageUp/PageDown` or the mouse wheel scroll back through its output. The bottom border says which keys do what, and the title how the program ended: *done*, *failed, code 2* (its exit code), *ended by signal 9* or *killed* when you stopped it; the Screens list says the same. Once the program ended, `Enter` or `Esc` closes the screen and the panels are read again. A trailing `&` is accepted and runs the same way. How many lines each screen keeps is set in Options → System.

### 4.1 Command Line

* **`cd`** understands quoted names (`cd "My Docs"`, as drag & drop inserts them), `~` and `~/folder`, `cd -` (back to the previous folder), relative paths, and works inside SFTP and archive panels. Every `cd` is added to the folder history.
* **`z <words>`** jumps to the most frequent visited folder matching the words (see *Jump to a frequent folder*); `z` alone opens the list.
* **Editing:** `Left`/`Right`, `Home`/`End`, `Backspace`/`Delete` and `Ctrl+W` (delete the previous word) edit the line; a long prompt scrolls so what you type stays visible.
* **Completion:** `Tab` completes the file or folder name before the cursor; press it again for the next match.

---

<!-- help:tools -->
## 🧰 5. Utilities & Advanced Tools

* **Context Actions Menu:** Opens a popup menu containing actions (View, Edit, Copy, Move, Delete, Compress, Extract) relative to the highlighted file type. Detects archives (ZIP, 7z, RAR, ISO, TAR, GZ, BZ2, XZ...) and adds dynamic Archive Commands; **Extract** (`Shift+F2`) asks for the folder to unpack every selected archive into, proposing the other panel's folder (or the archives' own folder, with a note saying why, when the other panel shows an archive or a remote folder; a relative path is taken from the archives' folder), and **Test** decompresses every entry to check it.
* **Compress (`Shift+F1`):** packs the selected files and folders into a new archive in the other panel's folder (beside the files when that panel shows an archive or a remote folder). The dialog asks for the name, the format (`.zip`, `.tar.gz`, `.tar.zst` or `.7z`, changed with `←`/`→` or `Space`; a name typed with one of these extensions picks that format), the level (fast, normal or maximum) and, for zip and 7z, an optional password: the archive is encrypted with AES-256 (7z encrypts the file names too). The password is masked and is not kept anywhere. An archive that already exists is never replaced.
* **Archives as folders:** `Enter` (or `Ctrl+PgDn`) on a zip, tar, tar.gz/tgz, tar.bz2/tbz2, tar.xz/txz, tar.zst/tzst or 7z file opens it in the panel like a folder; with 7-Zip installed (found on `PATH` or in its usual folder) so do RAR, ISO, CAB, WIM, ARJ, LZH, CPIO, RPM, DEB, XAR, DMG, VHD/VHDX, SquashFS, CHM, split `.001` archives and single compressed files (`.gz`, `.bz2`, `.xz`, `.zst`, `.lzma`), read-only, as well as 7z archives whose codecs the built-in reader lacks (Deflate64...). The reduced 7-Zip Pairee downloads on Windows reads only CAB among those; the title shows the path inside it (`archive.zip/inner/dir`), subfolders open with `Enter` and `..` at the archive root goes back to the folder that holds it, with the cursor on the archive. `F3` and Quick View show entries (read into memory, up to 64 MiB). `F5` copies the selection out to the other panel through the Transfer Engine, using the same safe extractor as **Extract** (no paths outside the target, no writing through links, size limits); files that already exist follow the conflict setting (overwrite, overwrite older, skip, rename or ask), as **Extract** does. Zip, tar (plain, .gz, .bz2, .xz, .zst) and 7z archives can also be changed: `F5` from another panel copies files and folders into the archive (keeping their permissions and times) (an entry that already exists follows the copy dialog's conflict choice: overwrite, overwrite older, skip, rename or ask), `F4` edits an entry through a local copy written back on save, `F7` creates a folder and `F8` deletes entries and `F6` moves entries out of the archive or files into it (the archive is rewritten to a temporary file that then replaces the original, keeping its permissions; a move removes only what was copied, so an entry skipped because a file was in the way stays in the archive). Actions an archive cannot run (rename, attributes...) show a message. Copies into or out of an archive and deletions inside it are recorded in the undo journal as not undoable. An archive stored inside an archive also opens with `Enter`: it is extracted to a private temporary file the first time it is listed (up to 512 MiB) and is read-only there (view and Quick View work; copy it out of the outer archive to extract from it); `..` at its root returns to the containing archive. Archives on SSH panels cannot be opened as folders.
* **Folder Compare:** (**Commands → Compare folders**) Compares the left and right panel folders recursively in the background (`Esc` cancels) to identify files that are present in only one panel or differ in size/modification date, highlighting and tagging them; a folder present on both sides is listed as different when anything inside it differs. Modification times up to `compare_mtime_tolerance_secs` apart (2 s by default, the FAT granularity) count as equal; on Windows and macOS names are matched ignoring case. Either side can be a local folder, an SFTP folder or a folder inside an archive. The results list is walked with the arrows, `PgUp` / `PgDn`, `Home` / `End` and the mouse wheel. The differences are tagged in both panels: on the left what exists only there or differs, on the right what exists only there or differs (*Folder compare tags both panels* in **Settings → Panel**; off, only the left panel is tagged).
* **Synchronize Folders:** (**Commands → Synchronize folders**) Directory synchronization between the two panels:
  1. *Options:* direction (`Space` or `→` cycles, `←` goes back) — **Left → Right** (copy new and changed files to the right; a newer file on the right is not overwritten by default), **Right → Left**, **Both ways** (the newer file wins; same-time conflicts are skipped) or **Mirror Left → Right** (also deletes what exists only on the right); compare file contents with the transfer hash algorithm (same-size files are then equal only when their contents match); ignore hidden files; and a filter mask in the copy-filter syntax (`*.rs;*.toml` include, `!target` exclude, `;`-separated). `Enter` on any of them compares. Swap the panels (`Ctrl+U`) to mirror the other way.
  2. *Review:* after the comparison (background, `Esc` cancels) every difference is listed with its status, size and planned action, plus totals of files and bytes to copy or delete. Keys: `→`/`>` copy to the right, `←`/`<` copy to the left, `Del`/`D` delete (items on one side only), `S` skip, `Space` cycles the allowed actions, `Tab` changes the direction (resetting the default actions), `E` shows/hides equal files, `Enter` applies, `Esc` goes back to the options.
  3. *Apply:* plans that delete anything ask for an explicit confirmation (`Y`/`Enter`, `N`/`Esc`). The copies and deletes run as ordinary Transfer Engine jobs (progress, pause, cancel and log in the transfer panel); copies overwrite the target and keep the source modification time, and deletions follow the "delete to recycle bin" setting. Local folders and folders inside archives can be synchronized (zip, tar and 7z archives accept copies and deletions); SFTP panels cannot.
* **Folder sizes:** `Space` or `F3` on a folder, or `Ctrl+Alt+S` (`Alt+S` in Standard) / **Commands → Folder sizes** (selected folders, or every folder when none is selected), computes the folder's total size in the background; tagging a folder (`Insert`, a click) measures it too. The size column shows it (a folder without a single byte keeps `<DIR>` rather than "0 B") until you change directory; when the folder is reread (`Ctrl+R`, after an operation or an automatic refresh) folders whose modification time changed are measured again. `Esc` stops the calculation. Symbolic links are not followed, hard links are counted once (Linux/macOS) and folders that could not be read completely are marked with `+`. Works on local and SFTP panels.
* **Disk usage view:** `Ctrl+Alt+D` (`Alt+D` in Standard) / **Commands → Disk usage** scans the current folder (cancellable with `Esc`, with live progress) and lists its contents largest first with a percentage and a bar. `Enter`/`→` opens a subfolder, `←`/`Backspace` goes back, `Del`/`F8` deletes the highlighted item through the regular delete confirmation (the item leaves the list when the delete job finishes, also on SFTP panels, without a rescan), `r`/`F5` rescans. The result is cached: reopening the view on the same folder is instant.
* **Branch view:** `Ctrl+Alt+X` (`Ctrl+Shift+B` in the Standard preset, as in Total Commander) / **Commands → Branch view** lists every file below the current folder in one flat list, each named by its path relative to the folder (the title shows `[branch]` and counts the files while they are read in the background). Sorting, filters, quick search, selection, viewing, editing, copying (the files land flat in the target), moving, renaming (in their own folder) and deleting work as usual. Links are listed but not entered; hidden folders are entered only while hidden files are shown. The action again, or leaving the folder, returns to the normal listing. Works on local, SFTP and archive panels. It is kept in the saved session and refreshes itself when files change in any subfolder (with auto-refresh on).
* **Jump to a frequent folder:** `Ctrl+Alt+Z` (`z` in the yazi preset) / **Commands → Jump to folder** lists the folders you visited, the most frequent and recent first (frecency, as zoxide ranks them); typing filters them fuzzily and `Enter` goes there. On the command line, `z <words>` jumps straight to the best folder matching all the words (the last one should match the folder's own name), and a bare `z` opens the list. Folders that no longer exist on a local disk are left out of the list and forgotten (folders on network shares are kept unchecked). The ranking is kept in `frecency.toml` next to the configuration (at most 500 folders, written atomically) only while "Save folders history" is on.
* **Compare files:** `Ctrl+Alt+C` / **Commands → Compare files** compares the two files selected in the panel, or the file under the cursor in each panel, outside Git. Text files (any encoding the viewer detects) show a line diff, unified or side by side with line numbers (`Tab` switches); binary and very large files show whether they are identical, with their sizes and BLAKE3 hashes. The Git diff view uses the same viewer.
* **Find duplicates:** `Ctrl+Alt+U` / **Commands → Find duplicates** searches the selection (or the current folder) for files with the same contents: choose the smallest size (in bytes, or with a unit: `4 KiB`, `10 MB`), the hash algorithm, whether to skip version-control folders (`.git`, `.hg`, `.svn`: on by default, since their files look alike and deleting one breaks the repository; a folder you selected yourself is always searched) and whether to follow symbolic links (off by default; when on, a file reached through a link and its own path counts once and links looping back are skipped); hard links count once. The search runs in the background with its progress; results are grouped with each group's size and wasted space, each file named by its path below the panel's folder. `Space` marks a file, `n` / `o` / `f` mark every copy but the newest / oldest / first of each group, `u` unmarks all, `Del`/`F8` deletes the marked files and `t` sends them to the trash (through the usual confirmation; deleted files leave the list), `Enter` shows the file in the panel.
* **OS Task Manager:** Displays a table of active system processes with PIDs, names, and memory consumption, read again every two seconds while it is open (the filter and the cursor stay). `Del` or `k` ends the process and `r` restarts it; both ask first: `Enter` asks it to end (SIGTERM), `F` forces it (SIGKILL) and `Esc` cancels. `/` filters the list.
* **Folder tree:** `Alt+F10` (and `F10` in the Copy / Move dialog) shows the folders below the current one (or the destination), three levels deep; files are not listed. `Enter` goes to the folder under the cursor (or makes it the destination); `Backspace` or `Enter` on `..` show the tree of the folder above, up to the root.
* **File Descriptions:** Supports editing and saving file description tags to hidden `Descript.ion` lists (`Ctrl+Z` in the Norton preset and in the Neovim and yazi presets that inherit it; in the Standard preset the action "Describe file" has no key until you assign one in the shortcuts list).
* **File Associations:** Map file extensions (e.g., `*.py`) to custom launch commands.
* **Custom User Commands Menu:** Define custom shell commands or script execution shortcuts to run on highlighted or tagged files. The popup opens with `F2` (in the Standard preset, from **Commands → User menu**) and ships with a small set of built-in shortcuts (Refresh, Toggle hidden, Swap panels, Task list, Git panel, **Create folder**, new tab, open in a new tab, close tab, Quick filter, Help, Edit).
* **Drive Select Panel:** (`Alt+F1` / `Alt+F2` in the Norton preset, or **Commands → Hotplug devices**) Displays the drives to switch panel paths: the drive letters on Windows; on Linux the main folders plus the disks mounted below `/media`, `/run/media` and `/mnt` (USB drives, extra disks) and mounted network shares (NFS, SMB, SSHFS); on macOS also the volumes in `/Volumes`. The list is read again every two seconds while it is open, so a drive plugged in or mounted meanwhile appears in it. Next to each drive are its file system, free space and size (and its name, on Windows); a drive that does not answer within a moment (a network share that stopped responding) is listed without them instead of holding up the list.
* **Task List:** (`Ctrl+W`) The running processes with their PID, name, processor share (Linux: the part of one processor used over the last two seconds, so a busy process on several cores goes over 100) and memory. The list is read again every two seconds. `s` changes the column it is sorted by (PID and name smallest first, processor and memory largest first; the column is marked ▲ or ▼), `h` shows or hides the kernel's own threads (hidden at first, dimmed when shown), `/` filters by name, `Del` or `k` ends the process and `r` restarts it (ends it and starts the same command line again); both ask first.

---

## 🌐 6. Smart Auto-Update System

Pairee features a fully integrated auto-update system that determines how your application was installed and processes updates securely and automatically.

### 6.1 Interactive Notification & Releases Popup
* **Automatic Checks:** If enabled, Pairee checks the latest GitHub releases in the background at startup.
* **Update Badge:** If a new release is available, a yellow `▲ UPDATE` indicator badge appears over the last cell (`F12`) of the function-key bar at the bottom.
* **Release Notes Viewer:** Clicking on the badge or selecting `Check for updates` from the `F9 (Options)` menu opens the Update dialog. This popup fetches and formats the release notes / changelog directly from GitHub and shows the release size.

### 6.2 Platform & Package-Manager Actions
Pairee checks 13 different installation paths to apply updates correctly:
* **Direct Binaries:**
  - **Linux / macOS (tar.gz):** Downloads and performs an atomic binary replacement in the active run path. A restart is prompted. Run as root (`sudo pairee`), Pairee only replaces a program that root owns, such as the copy the Linux installer made for `sudo`; your own copy is updated without sudo, so its files stay yours.
  - **Windows (ZIP):** Downloads the release and replaces the executable in place: Windows cannot overwrite a running program but can rename it, so the running `pairee.exe` is renamed aside, the new one takes its name (the old one is put back if that fails) and the leftover is removed on a later start. A restart is prompted.
  - **Windows (Inno Setup):** Downloads the installer and executes it silently in the background (`/VERYSILENT`).
* **Package Managers:** If Pairee detects it was installed via a package manager (e.g., `apt`, `dnf`/`rpm`, `pacman`, `nix`, `snap`, `flatpak` on Linux, or `winget`, `scoop`, `chocolatey` or the Microsoft Store on Windows), it displays the exact console command required to update Pairee (e.g., `winget upgrade FittyAr.Pairee` or `sudo apt-get install --only-upgrade pairee`). You can easily view this command to run it in your shell.

### 6.3 Secure Signature Verification
To prevent running compromised binaries, Pairee's built-in downloader fetches the release asset into memory and checks it twice before installing anything from that same buffer: the SHA-256 hash against the release's `.sha256` file, and the minisign signature (`.minisig` file) against the Pairee release key pinned in the binary, whose signed comment must name that very file. Both checks are mandatory: if either file is missing or does not match, the update is refused.

---

## 🧩 7. Plugin System & Developer Tools

Pairee supports a Lua-based plugin system that allows extending the file manager with custom commands, file previewers, and lifecycle hooks.

### 7.1 Plugin Manager

Open the Plugin Manager via **Top Menu Bar → Files → Plugin commands**. Its key is `F11` (the Standard preset gives it none). It has three tabs:

- **Installed:** Lists all installed plugins with version, trust badge, and available updates. Use `Enter` (or `c`) to edit its settings, `t` to trust it, `e` to enable or disable it, `p` to pin it and `D` to uninstall it.
- **Registry:** Search the online plugin registry and install plugins in the background.
- **Developer Tools:** Available when `plugins_developer_mode = true` in settings. Provides the initialization wizard, lint, package, and submit tools.

### 7.2 Initializing a New Plugin

In the **Developer Tools** tab, select **Initialize New Plugin** and follow the step-by-step wizard:
1. Enter the plugin **name** (used as folder name and manifest identifier).
2. Enter a short **description**.
3. Enter the **author** name.

Pairee then clones the boilerplate files from the built-in `plugin-template` branch:

```
my-plugin.pairee/
├── manifest.toml     ← name, description, author pre-filled
├── main.lua          ← ready-to-run Lua entry point
├── lang/en.toml      ← default English translation keys
├── help/en.md        ← user-facing help documentation
├── icon.png          ← 256×256 placeholder icon
└── screenshots/
    └── screenshot1.png
```

### 7.3 The `plugin-template` Branch

The file contents above come from a **dedicated orphan git branch** (`plugin-template`) in the Pairee repository — it is never shown in any plugin list. Pairee locates the local repository automatically by walking up from the binary's path. You can also set `PAIREE_REPO_DIR=/path/to/pairee` as an environment variable to override this.

If the repository is not available (e.g. installed as a standalone binary), the template branch is cloned from GitHub, which needs an Internet connection.

### 7.4 Developer Tools Commands

| Action | Description |
|--------|-------------|
| **Init** | Create a new plugin from the template |
| **Lint** | Check the active dev plugin: manifest, unsafe Lua calls and key conflicts with the presets |
| **Package** | Scan files, generate SHA-256 hashes, and output registry entry |
| **Submit** | Package and commit the plugin, then open a Pull Request against `plugin-registry` from a new `plugin/<name>-<version>` branch: in `FittyAr/Pairee` if your account may push there, otherwise in your fork (made automatically). It never pushes to `plugin-registry`, `master` or `main`. Without a GitHub token it prints the commands to do it by hand |

> **Tip:** Edit the template for future plugins by checking out the `plugin-template` branch, modifying files, and committing. New plugins created after that point will use your updated boilerplate.

---

## 📖 8. Advanced Integration Manuals

For complex modules, please consult their dedicated documentation guides:
* **Remote Connections (SFTP, FTP, FTPS, WebDAV, S3):** See [Remote Connections Manual](ssh_sftp.md).
* **Git Integration:** See [Git Integration Reference Manual](git_integration.md).
* **Detailed Configurations:** See [Configuration Settings Manual](configuration_details.md).
* **Keyboard Shortcuts Cheatsheet:** See [Keyboard Shortcuts Guide](keyboard_shortcuts.md).
* **Plugin Developer Guide:** See [Plugin Developer Guide](../../docs/plugin-dev-guide.md) and [Lua API v1](../../docs/api/lua/v1.md).


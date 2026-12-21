## [Unreleased]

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
- Dependencies updated to their latest versions (git2 0.22, sevenz-rust2 0.29, lzma-rust2 0.27, quick-xml 0.43 and libunftp 0.27 among them); Zstandard archives use the zstd library.

### Deprecated

### Removed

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

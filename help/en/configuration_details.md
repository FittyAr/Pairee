# Configuration Settings Manual

This manual describes, field by field, the options available in Pairee's Setup Dialog (`F9 -> Options -> Configuration`; also `Ctrl+,` in the Standard preset).

Keys: `Tab` switches between the tab list and the settings, `↑`/`↓` move, `Space` or `Enter` toggles a box or edits a value, and `←`/`→` step a `< value >` selector back and forth. `F9` saves, `Esc` cancels.

> **Note:** only options that have an effect are offered. Options from older releases that never did anything (for example file descriptions, info panel name formats, plugin manager compatibility flags, editor code pages or the external editor command) were removed; if your `config.toml` still contains them they are ignored.

---

## 📂 Tab 0: System Settings

This tab controls file processing, history recording, escalation permissions, and sorting collations.

### File Operations
* **Delete to Recycle Bin:**
  - *Description:* When enabled, deleted files are moved to the OS recycle bin (trash). If disabled, files are deleted permanently (unrecoverable without forensics). On by default; `Shift+Delete` (or the *Delete permanently* action of your keymap) always deletes without the trash.
* **Overwritten files go to the Recycle Bin:**
  - *Description:* When a copy or move replaces an existing file, the old file is sent to the recycle bin (trash) first, so undoing the operation brings it back. Turn it off to replace files in place (`transfer_trash_replaced` in `config.toml`; on by default).
* **Close the Transfer Engine when its jobs end without errors** (`transfer_close_panel_when_done`, off by default):
  - *Description:* The expanded Transfer Engine (opened by you or by a conflict) folds back into its bar once every job has ended without errors and without leaving files out. Off, it stays open until you close it with `Esc`.

### Optional features
* **SSH / SFTP connections:**
  - *Description:* Shows Connect SSH in the panel menus and allows the connect action. Disconnect still works if a session is already open.
* **Lua plugin system:**
  - *Description:* Loads plugins at startup and shows Plugin commands. Turning this off skips plugin load until the next launch after you re-enable it.
* **Image preview (F3 / quick view):**
  - *Description:* Decodes PNG/JPEG/etc. in the internal viewer and quick view. Off = treat images as text/hex.

### History Preservation
* **Save commands history:**
  - *Description:* Saves terminal command-line prompt history across sessions.
* **Save folders history:**
  - *Description:* Remembers recently visited paths in both panels.
* **Save view and edit history:**
  - *Description:* Stores the paths of recently viewed or edited files in history lists.

### Environment & Registry
* **Use Windows registered types** (shown on Windows only):
  - *Description:* (Windows only; not shown on other systems) Queries the system registry to load associations and descriptions.
* **Automatic update env variables:**
  - *Description:* Updates terminal environment variables (like PATH) dynamically when modifications are made in the system.

### Permissions & Elevation
* **Request admin modification:**
  - *Description:* An operation the system refuses for lack of permission (create folder, rename, permanent delete, copy, move) is retried at once with administrator rights (sudo/UAC). When off, Pairee asks first.
* **Request admin reading:**
  - *Description:* A folder or file you may not read can be read (and viewed with `F3`) as administrator: Pairee asks first, then `sudo` asks for your password (Linux and macOS; only `sudo` is needed). See *Reading folders as administrator* in the features guide.

### Sorting Collation & Saving
* **Sorting collation:**
  - *Options:* `< linguistic >` (alphabetical order) or `< natural >` (like linguistic, but numbers inside names are compared numerically, the same as *Treat digits as numbers*).
* **Treat digits as numbers:**
  - *Description:* Sorts numerically (natural sort). E.g., `file2` comes before `file10`. On by default.
* **Case sensitive sort:**
  - *Description:* Sorts uppercase names separately from lowercase names.
* **Auto save setup:**
  - *Description:* Saves all modified configuration parameters automatically to the config file when exiting Pairee, including the panel defaults (view, sort, visibility) used when there is no session to restore.

---

## 📂 Tab 1: Panel Settings

Controls layout columns, directory display filters and updates.

### Panel Display & Selection
* **Show hidden and system files:**
  - *Description:* Toggles rendering dotfiles (Linux/macOS) and system hidden files.
* **Highlight files:**
  - *Description:* Renders files in different colors based on their file extensions.
* **File information (Ctrl+L) in the passive panel** (`info_in_passive_panel`, on by default):
  - *Description:* The file information takes the place of the passive panel and follows the cursor, as in Far; off, it opens as a window.
* **Show the last command's output behind hidden panels** (`show_last_output`, on by default):
  - *Description:* With both panels hidden (`Ctrl+O`), shows what the last command printed, as Far's user screen; off, the area stays empty.
* **Mark pipes, sockets and devices** (`special_file_marks`, on by default):
  - *Description:* Shows `|` before a named pipe (FIFO), `=` before a socket and `#` before a device on local panels, as `ls -F` does; off, they look like ordinary files.
* **Folder compare tags both panels** (`compare_mark_both_panels`, on by default):
  - *Description:* *Compare folders* tags the differences in the right panel too (what exists only there, and what differs), as Far does; off, only the left panel is tagged.
* **Select folders:**
  - *Description:* Whether selections of many entries at once take folders as well as files: masks (`+` / `-`), Select all, Invert selection (`*`), Shift+click and right-drag ranges, and visual mode. Insert, Space, Ctrl+click and a right click always toggle the entry under the cursor, folder or not. `..` is never selected.

### Sorting
* **Sort folder names by extension:**
  - *Description:* When sorting by extension, orders the folders among themselves by their suffix (`lib.d` after `src`) instead of treating folders as having no extension. Folders are listed above the files either way.
* **Allow reverse sort modes** (`allow_reverse_sort`, off by default):
  - *Description:* Choosing the sort mode the panel already uses again (`Ctrl+F3`...`Ctrl+F11`, **Left/Right → Sort by**) reverses the order; choosing it once more sorts ascending again, and choosing another mode sorts by it in ascending order. Folders stay above the files in either direction. Off, choosing the current mode changes nothing. The order can always be reversed with the *Reverse order* box of **Sort modes** (`Ctrl+F12`).
* **Show sort mode letter:**
  - *Description:* Displays a single letter indicator (e.g. `N▲` for Name, `S▼` for Size in reverse) in the panel title.

### Updates & Information
* **Refresh panels automatically when folders change** (`auto_refresh`, on by default):
  - *Description:* The folder shown by each side's active tab is watched; files created, deleted, renamed or changed by other programs appear by themselves within a fraction of a second, keeping the cursor and selection, together with updated Git badges and folder sizes. A burst of changes (a large copy) refreshes the panel about every two seconds instead of on every file. Archive panels are not watched (use `Ctrl+R`); SFTP panels only with the option below.
* **Poll interval for network folders (seconds)** (`auto_refresh_poll_secs`, default 3):
  - *Description:* Network shares (SMB/NFS mapped drives, UNC and WSL paths) and other file systems without reliable change notifications are checked on this interval instead (modification time and number of entries). Polling is also the fallback when a folder cannot be watched.
* **Also poll SFTP panel folders** (`auto_refresh_ssh`, off by default):
  - *Description:* The folder of an SFTP panel is checked over the connection (one `stat` and one directory listing) on the interval below and reread when it changed. Off by default because every check is a network round trip on the panel's connection.
* **SFTP poll interval (seconds)** (`auto_refresh_ssh_poll_secs`, default 30):
  - *Description:* Interval between the checks of an SFTP folder (cycles 10, 15, 30, 60, 300).
* **Disable panel update object count:**
  - *Description:* Taken literally: folders holding more objects than this (0 = no limit) are not reread automatically, neither after operations nor by the automatic refresh (they are not watched or polled at all). `Ctrl+R` always rereads.
* **Show files total information:**
  - *Description:* Renders aggregated counts and total bytes at the bottom status line.
* **Show free size:**
  - *Description:* Displays the free space of the current drive on a line below the panel.

### Appearance
* **Show column titles:**
  - *Description:* Renders the headers (Name, Size, Date) above panel lists.
* **Show status line:**
  - *Description:* Shows the active selection count details.
* **Show scrollbar:**
  - *Description:* Displays vertical scrollbars in panels.
* **Show ".." in root folders:**
  - *Description:* Renders parent folder links (`..`) even when in root directories (e.g. `/` or `C:\`).

---

## 📂 Tab 2: Interface Settings

Configures UI general appearance, terminal rendering, and modal workflow.

### General
* **Clock:** Shows the time (hours and minutes) in the top right: at the end of the menu bar when it is always shown, otherwise over the top-right corner of the panels (the title of the right panel makes room for it).
* **Mouse:** `Auto` (default) captures the mouse when the terminal reports it (not on the Linux VT console or `TERM=dumb`), `On` always captures, `Off` never does and leaves the terminal its own text selection. The `PAIREE_MOUSE=0|1` environment variable overrides detection and `--no-mouse` turns capture off for one run. The **Release mouse** action (`toggle_mouse_capture`, unbound by default) hands the mouse back to the terminal until it is used again; most terminals also select text with `Shift` + drag while Pairee captures. Configs from older releases with `mouse_support = true/false` keep working.
  * **Right click on a file:** tag it (and drag to tag a range) or open the context menu.
  * **Double-click interval (ms):** longest pause between the two clicks of a double click (250 to 900).
* **Show bottom F-keys bar:** Toggles the F1-F12 shortcuts line at the bottom.
* **Always show the menu bar:** Toggles persistent visibility of the top menu bar.
* **Restore last session:** Saves tabs, folders, the focused side, panel visibility and Quick View to `session.toml` on exit and reopens them at startup (folders given on the command line win). SFTP tabs reconnect from their preset when shown. On by default.
* **Left panel opens / Right panel opens:** The folder each panel shows at startup: *the home folder*, *the folder Pairee starts in* or *the last folder used* (where the panel was when Pairee closed; the home folder the first time). Defaults: the left panel opens the home folder, the right one the last folder used (`left_start_folder` / `right_start_folder` = `home`, `launch` or `last`). The last folder is remembered even with *Restore last session* off. Folders given on the command line always win.

### Keybindings
* **Keybindings preset:** Cycle the presets Norton / Standard / Neovim / yazi (and your own preset files). A status line shows whether the selected preset (plus your changes in `keybindings.toml`) loaded cleanly.
* **View keymap issues:** Opens the full list of rejected chords, duplicates, and warnings. Far-style `Gray+` / `Gray-` / `Gray*` aliases map to `Plus` / `-` / `*`.

### Workflow
* **Enable Yazi workflow:**
  - *Description:* Enables Yazi/Ranger-style modal keyboard workflow. Pressing `s` opens the Sort panel and `v` opens the View panel at the bottom (only active when the command line is empty).

---

## 📂 Tab 3: Confirmations Settings

Specifies which operations require an explicit warning dialog before proceeding.

### File Operations
* **Confirm copy / move:** Prompts before performing copies or moves. What happens when a destination file already exists is decided by the transfer itself (see `transfer_conflict_resolution` in `config.toml`).
* **Confirm delete / delete non-empty folders:** Prompts before deleting items or directories containing files.
* **Confirm interrupt operation:** Ask before terminating background processes.

### General
* **Confirm reload edited file:** Asks before `Ctrl+R` in the editor reloads the file from disk and discards unsaved changes.
* **Confirm clear history list:** Prompts before wiping database lists.
* **Confirm exit:** Prompts before quitting Pairee.

---

## 📂 Tab 4: Language & Plugins Settings

### Language
* **Main language:** Selects the active translations database (detects TOML files in the `/lang` directory).

### Plugins
* **Secure Mode for all plugins:** Runs every plugin with the Secure Mode restrictions (same switch as `s` in the Plugin Manager). Pressing OK saves it and reloads the plugins at once.
* **Plugins developer mode:** Enables the plugin developer tools (development folder and test plugin).

---

## 📂 Tab 5: Editor/Viewer Settings

### Viewer
* **Use external viewer for F3:** F3 runs the view command of the file's association (see *File Associations Editor* below) and `Alt+F3` opens the internal viewer; when off it is the other way round.
* **Use external command when opening files with Enter:** Enter runs the association's open command instead of opening the internal viewer.
* **Tab size / Show scrollbar:** Tab width and scrollbar of the internal viewer.
* **Detect encoding automatically:** Detects the encoding of viewed files (byte-order mark, UTF-16, UTF-8, legacy code pages). When off, **Default encoding** is used for every file (a matching byte-order mark is still skipped). `F8` in the viewer always lets you switch.
* **Default encoding:** Encoding used when detection is off (`viewer_default_codepage`, an encoding name such as `windows-1252`; Enter cycles through the list).

### Built-in Editor
Pairee edits files only with its built-in editor (`F4`); there is no external editor option.
* **Tab size:** Width of a tab stop (2, 4 or 8 columns).
* **Expand tabs:** *Do not expand tabs* inserts a tab character; *Expand new tabs to spaces* makes `Tab` insert spaces up to the next stop; *Convert all tabs to spaces* also converts the tabs already in a file when it is opened.
* **Auto indent:** `Enter` starts the new line with the indentation of the current one.
* **Show line numbers:** Shows the line-number gutter.
* **Cursor at the end:** Opens files with the cursor on the last line.
* **Lock editing of read-only files:** Read-only files open locked; use `Shift+F2` to save a copy.
* **Warn when opening read-only files:** Shows a notice when a read-only file is opened.
* **Open a new file (Shift+F4) in the editor** (`editor_open_new_files`, on by default): a file made with *New file* opens in the editor at once, as in Far. Several names at once (`a;b;c`) and yazi's create (`a`) never open it.
* **Syntax highlighting (editor and viewer):** Colors source files by language (`syntax_highlighting`). The colors are the theme's `[syntax]` group (see *Color groups*).
* **Highlight files up to:** Larger files open without highlighting (`syntax_highlighting_max_kb`; Enter cycles 512 KiB, 1, 2, 8 and 32 MiB).

Both settings apply at once to the editors and viewers already open. After *Save as* with another extension, the editor highlights the file as the new language.

### Syntax highlighting definitions
Pairee knows Rust, C, C++, C#, Go, Java, Kotlin, Swift, JavaScript, TypeScript, Python, Ruby, PHP, Lua, shell scripts (sh, bash, zsh), PowerShell, batch files, HTML, CSS, XML, JSON, YAML, TOML, INI, Markdown, SQL, Makefiles, Dockerfiles and diffs. Each language is a small TOML file. To add a language, or to change a built-in one, put a `<name>.toml` file in the `syntax` folder of the configuration directory (next to `config.toml`). Pairee reads the folder again when a file in it changes, or with the *Reload syntax highlighting definitions* command (command palette), and highlights the open editors and viewers again. A file whose `name` is the name of a built-in language replaces it. A file that cannot be read or whose patterns are not valid is skipped and Pairee says why; if it worked before, its previous version stays in use until it is fixed.

```toml
name = "Notes"                  # shown in the editor status line
extensions = ["note", "notes"]  # without the dot, any case
names = ["NOTES"]               # whole file names (optional)
filename = '^notes[-_]'         # regular expression on the file name (optional)
first_line = '^#!.*\bnotes\b'   # regular expression on the first line (optional)
case_insensitive = false        # match every pattern ignoring case (optional)

[[rule]]                        # color every match of a pattern...
kind = "keyword"
words = ["TODO", "DONE"]        # ...or any of these whole words

[[rule]]
kind = "function"
pattern = '@(\w+)'
group = 1                       # color only this group of the match (optional)

[[region]]                      # from `start` to `end`, possibly over several lines
kind = "string"
start = '"'
end = '"'
skip = '\\.'                    # passed over while looking for the end (optional)

[[region.rule]]                 # rules and regions inside the region
kind = "constant"
pattern = '\\.'
```

Regions have three more options, for what plain patterns cannot say:

```toml
[[region]]                      # a heredoc: ends at the word that opened it
kind = "string"
start = '<<-?\s*([A-Za-z_]\w*)'
end = '^\s*${1}$'              # ${1}: the text of group 1 of the start

[[region]]                      # a regular expression literal, not a division
kind = "string"
start = '/'
end = '/[a-z]*|$'
after = '(?:^|[(,=:\[!&|?{};]|\breturn)\s*$'   # the text before the start must match

[[region]]                      # the inner text is highlighted as another language
kind = "tag"                    # with `include`, colors only the start and the end
start = '<script\b[^>]*>'
end = '</script\s*>'
include = "JavaScript"          # a language name or extension; '${1}' takes it from the start
```

* **`${N}` in `end`** is replaced, when the region opens, by the text that capture group `N` of `start` matched, taken literally: heredocs, Rust raw strings (`r#"…"#`), Lua long brackets (`[==[…]==]`), Markdown fences of the same length. The group must exist in `start`.
* **`after`** is a pattern tried on the text before the start on the same line (up to 256 bytes back); the region starts only where it matches, so it usually ends in `\s*$`.
* **`include`** names a language (by name, else by extension or file name, any case) whose rules and regions apply inside; the region's own `end` still closes it, whatever the included language left open. With `'${1}'` the language comes from the start (the info string of a Markdown code block). When no such language exists the region's own rules apply. Languages nest at most 4 deep.
* **`host`** (at the top of a file, e.g. `host = "HTML"`) makes files of the language start in another language that includes it: PHP files are HTML with PHP inside `<?php … ?>`.

* **Kinds** are the theme's `[syntax]` colors: `comment`, `string`, `keyword`, `constant`, `function`, `type_name`, `operator` and `tag`.
* **Patterns** use the syntax of the Rust `regex` crate (no look-around or back-references: use `${N}` and `after` above). Write them in single quotes (`'...'`) so backslashes are kept as they are.
* **Rules** apply in order: a later rule paints over an earlier one. They only see the text outside regions, or inside the region they belong to.
* **Regions** win over rules: where several regions could start, the earliest one wins (the first declared on a tie). Use `end = '$'` for a region that ends with the line (line comments), and an empty `end = ''` for a single token that nothing can split (a character literal such as `'"'`).
* **Detection:** a file name in `names` wins over `filename`, which wins over the extension, which wins over the first line. Your files are tried before the built-in ones.
* Only the first 4 KiB of a very long line are highlighted.

The built-in definitions are in the [`syntax`](https://github.com/FittyAr/Pairee/tree/master/syntax) folder of the source code; copy one as a starting point.

---

## 📂 Tab 6: Colors Settings

### Theme Configuration
* **Theme:** Choose the color theme: `slate` (default), `classic_blue`, or one of your own (every `themes/<name>.toml` of the configuration folder is listed after the built-in ones). The whole screen shows the theme at once while you go through them; `Esc` or *Cancel* goes back to the one you had, OK keeps it.
* **Terminal colors:** How many colors the terminal draws (`color_depth`): `detect` (the default; asks the terminal through `COLORTERM`, `TERM` and `TERM_PROGRAM`), `millions (24-bit)`, `256` or `16`. The built-in themes use exact `#RRGGBB` colors so they look alike in every terminal; with 256 or 16 colors each one is drawn as the nearest the terminal has. Choose it by hand when a terminal draws wrong colors (24-bit escapes it does not understand) or when you go through SSH, which drops `COLORTERM`.
* **Color groups / Highlighting:** Edit specific color values for UI components and customized file extensions. The `syntax_*` groups (comment, string, keyword, constant, function, type_name, operator, tag) color the syntax highlighting of the editor and viewer; in a theme file they are the `[syntax]` table, and a theme without it uses the default colors. The `ui_*` groups are the semantic colors of dialogs, status labels and progress bars (the `[ui]` table of a theme file; missing entries keep their defaults): `accent` (informational dialogs, progress bars), `accent_alt`, `warning` (confirmations, key hints, hotkeys), `warning_alt`, `danger` (destructive dialogs, deleted files, cancelled jobs), `error` (error messages, conflicts, failed jobs), `success`, `success_alt` (completed jobs), `muted` (hints, separators, inactive items and the menu and key bar backgrounds), `secondary` (details and logs), `info` (folders in lists), `link`, `special` (untracked files, code in help pages), `strong` (emphasized text), `badge_fg` (text on colored labels) and `alert_bg` (the file conflict dialog of transfers).

---

## 📂 Tab 7: Git Settings

### General
* **Enable Git integration:** Globally enable/disable Git dashboard hooks.

### Author Identity
* **Author name / Author email:** Override author details for commits. If left blank, Pairee reads from system git config files.
* **Max log entries:** Limits how many commits to show in log listings.
* **Show branches and tags in the log** (`git_log_refs`, on by default): names the branches and tags pointing at each commit.
* **Draw the commit graph in the log** (`git_log_graph`, off by default): a graph column before each commit. The history is then read in graph order (children before parents), which reads all of it first: on very large repositories the log takes longer to open.
* **Commit diff starts with author, date and message** (`git_diff_commit_header`, on by default): `d` on the Log tab shows the commit's header before its diff, as `git show`.

---

## 🔗 File Associations Editor

File Associations allow you to map file name patterns (glob masks) to custom launch commands. This editor is accessible via **Top Menu Bar (F9) → Commands → File Associations**.

### Keyboard Shortcuts in the Editor
* `Up` / `Down`: Navigate through the list of rules.
* `A` / `a` / `Insert`: Add a new association rule. You will be prompted sequentially to enter:
  1. **Mask:** Glob pattern (e.g. `*.rs` or `*.{jpg,png}`).
  2. **Open Command:** The terminal command to run when opening the file (e.g. `explorer %f` on Windows or `xdg-open %f` on Linux). The `%f` placeholder will be replaced with the selected file path.
  3. **View Command (optional):** Command for the F3 viewer. If left blank, it falls back to the open command.
* `E` / `e` / `Enter`: Edit the highlighted rule. Follows the same step-by-step input fields as adding a rule.
* `T` / `t`: Mark the highlighted rule's open command as a **terminal program** (`less`, `vim`, `nano`...) or not (the *Terminal* column says `Yes`). Enter gives a terminal program the terminal: Pairee's interface is suspended while it runs and comes back after it ends and you press Enter, as with the command line. Any other program is taken for a graphical one (or a launcher such as `xdg-open`) and is started detached, with no terminal, so it can never write over the interface or read its keys. Rules start unmarked; a console program left unmarked gets no terminal and usually ends at once.
* `D` / `d` / `Delete`: Delete the highlighted rule from the list.
* `Esc`: Exit the editor or cancel editing.

Commands run without a shell: `%f` is passed as a single argument (a name with spaces arrives whole), and `|`, `>` or `&&` are not interpreted. Enter runs the open command only when *Use external command when opening files with Enter* is on (Settings › Editor/Viewer); F3 runs the view command, always on the terminal, when *Use external viewer for F3* is on.

All changes are automatically saved to your `associations.toml` file (a rule marked as a terminal program has `terminal = true`).

---

## 📋 User Menu (usermenu.toml)

The user menu (`F2` in Norton) lists your own commands, then built-in entries (refresh, show hidden files, swap panels, task list, Git, new folder, tabs, quick filter, help) and *Edit user menu*, which opens `usermenu.toml` in the configuration folder (created from a commented template the first time). Each command has a key that runs it from the menu; `{f}` in it is the file under the cursor and `{p}` its full path, both quoted for the shell:

```toml
# show_defaults = false   # list only your commands (must come first)
[commands]
"1" = "cargo build"
"G" = "git log --oneline {f}"
```

A command whose key is the key of a built-in entry replaces that entry. Adding commands keeps the built-in entries; `show_defaults = false` at the top of the file hides them.

---

## ⚙️ Configuration File Settings (config.toml)

Some advanced parameters can be configured directly inside your `config.toml` file (located in your configuration folder):

### Auto-Update Configurations
* **`auto_update_check`** (`bool`, default: `true`):
  - *Description:* When enabled, Pairee queries GitHub Releases asynchronously at launch to check for new updates.
* **`dismissed_update_version`** (`string`, default: `null` / empty):
  - *Description:* Stores the version string (e.g., `v1.2.3`) of an update that was explicitly ignored or dismissed by the user, preventing future notification popups for that specific release. You can clear this value to re-enable checks for that version.

### Diagnostics (opt-in)
* **`telemetry_crash_reports`** (`bool`, default: `false`):
  - *Description:* Send error reports to Pairee's developer: for a crash, the scrubbed panic message and the source line; for an internal error, only the source line. Reports wait as readable JSON in the data folder (`telemetry/pending`) until sent. Also in Settings → System → Diagnostics.
* **`telemetry_usage_stats`** (`bool`, default: `false`):
  - *Description:* Send one anonymous ping a day (version, system kind, install method, language, keymap preset, Linux distribution, terminal program), with no identifier.
* **`telemetry_asked`** (`bool`, default: `false`):
  - *Description:* Whether the first-start question about diagnostics was answered. `DO_NOT_TRACK=1` or `PAIREE_NO_TELEMETRY=1` in the environment turns diagnostics off and skips the question. See `docs/PRIVACY.md` for exactly what is and is not sent.

### Folder Compare & Synchronize
* **`compare_mtime_tolerance_secs`** (`integer`, default: `2`):
  - *Description:* Largest difference, in seconds, between the modification times of two files that folder compare and synchronize still treat as equal. The default of 2 seconds absorbs the 2-second time granularity of FAT/exFAT drives; set `0` for an exact match.

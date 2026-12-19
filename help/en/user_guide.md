# Pairee User Guide & Configuration Manual

This guide covers compilation, installation, customization presets, and custom themes formatting for **Pairee**.

---

## 🛠️ 1. Build & Installation Guide

### Compilation
Build the binary from the source directory using Cargo:
```bash
# Debug mode build (includes symbols)
cargo build

# Release mode build (optimized, stripped of debug logs)
cargo build --release
```
The compiled output is located at:
* **Windows:** `target/release/pairee.exe`
* **Linux/macOS:** `target/release/pairee`

### Installation
You can place the binary in your system path (e.g. `/usr/local/bin/` or `C:\Windows\System32\`) or run it directly from the target folder.
Make sure the `lang/` and `help/` directories are located alongside the executable or in the system share path (`/usr/share/pairee/` on Linux) to ensure localizations and manuals load correctly.

On the **first launch** (new config directory), Pairee asks which keyboard preset to use: **Norton Commander**, **Standard** (Windows Explorer / VS Code / Total Commander keys), **Neovim** or **yazi**. Enter selects; Esc keeps Norton. Change it later under Settings → Interface → Keybindings preset.

---

## 🎨 2. Custom TOML Themes

Themes are loaded from `%APPDATA%/FittyAr/Pairee/config/themes/` (Windows), `~/.config/FittyAr/Pairee/themes/` (Linux) or `~/Library/Application Support/FittyAr/Pairee/themes/` (macOS) in TOML format, one file per theme: `themes/<name>.toml` is the theme selected by name in the settings. Two themes are built in, `slate` (the default) and `classic_blue`; a file with the same name replaces the built-in one.

### Theme Properties Map
The colors are flat keys at the top of the file. `name` and every color below are **required**: a file that misses one (or has a syntax error) is ignored, the built-in theme is used and the error is reported. Only `marked_bg`, `[syntax]` and `[ui]` are optional, and any entry missing inside them keeps its default.
```toml
name = "my_theme"

panel_bg = "#0E1725"        # Panel background ("Reset": the terminal's own)
panel_fg = "#E6EDF3"        # Panel text
panel_border = "#4F86A8"    # Panel border frame
selection_bg = "#1AA4D7"    # Cursor line background
selection_fg = "#0E1725"    # Cursor line text
marked_fg = "#FFD75F"       # Tagged (selected) items, in bold
marked_bg = "#4A3D0C"       # Background of tagged items (optional, default "Reset")
header_bg = "#0E1725"       # Path header background
header_fg = "#1AA4D7"       # Path header text
cli_bg = "Reset"            # Command line background
cli_fg = "#E6EDF3"          # Command line text
fkey_num_fg = "#FFFFFF"     # F-key bar: key number
fkey_text_fg = "#0E1725"    # F-key bar: label
fkey_bg = "#1AA4D7"         # F-key bar background
popup_bg = "#16233A"        # Dialog background
popup_fg = "#E6EDF3"        # Dialog text
popup_border = "#4F86A8"    # Dialog border

[syntax]                    # Editor and viewer highlighting (optional)
comment = "#6E8394"
string = "#7EE787"
keyword = "#D2A8FF"
constant = "#FF9E64"        # Numbers, true / false, escapes
function = "#F5C542"
type_name = "#56D4DD"
operator = "#A9B8C6"
tag = "#58A6FF"             # Markup tags, headings, links

[ui]                        # Semantic colors of dialogs, labels and progress bars (optional)
accent = "#1AA4D7"
warning = "#F5C542"
danger = "#E5484D"
error = "#FF6B6B"
success = "#3FB950"
muted = "#5C6F7E"
# also: accent_alt, warning_alt, success_alt, secondary, info, link, special, strong, badge_fg, alert_bg
```
The values shown are those of the built-in `slate` theme: the blue of the Pairee logo on its navy. A tagged file has its own background and bold text, so it never looks like a file type of a similar color, and the cursor over a tagged file is a bar of the tag color. The meaning of each `[ui]` entry is listed under *Color groups* in the configuration reference, where the same colors can also be edited from inside Pairee.

Supported colors: `Black`, `Red`, `Green`, `Yellow`, `Blue`, `Magenta`, `Cyan`, `Gray`, `DarkGray`, `White`, the `Light` variants (`LightRed`, `LightGreen`, `LightYellow`, `LightBlue`, `LightMagenta`, `LightCyan`), `Reset` (the terminal's own color) and hexadecimal `#RRGGBB`. Names are not case sensitive; an unknown name is shown as `Reset`. Named colors are the terminal's own, so each terminal draws them its own way; `#RRGGBB` colors look the same everywhere, and on a terminal without 24-bit color they become the nearest of its 256 or 16 colors (Settings → Colors → *Terminal colors*).

---

## 🌐 3. Using Pairee over SSH & Modifier Keys (Ctrl / Alt)

When using **Pairee** remotely over SSH, you may notice that holding down `Ctrl` or `Alt` does not automatically update the bottom F-keys bar. This is a fundamental limitation of standard terminals and the SSH protocol, which only transmit bytes when a complete key combination is pressed (they do not send events when modifier keys are pressed or released alone).

To resolve this limitation, we have implemented several options to ensure you can still easily inspect and run these key combinations:

### 3.1 Manual Modifier Cycling (No Third-Party Apps Required)
You can press **`Ctrl+Alt+k`** (action "Cycle key bar modifiers", `cycle_fkeys_modifiers`; bound in the Norton preset and in the Neovim and yazi presets that inherit its keys, unbound in Standard, where you can assign it in the shortcuts list) to cycle the bottom F-key bar states manually (`Ctrl+p` is not this: it switches the inactive panel in Norton, and `Ctrl+P` opens the command palette):
* **First Press**: Locks the bottom bar to show `CONTROL` functions (e.g. F3: Name, F4: Extension).
* **Second Press**: Locks the bottom bar to show `ALT` functions (e.g. F3: View, F4: Edit).
* **Third Press**: Locks the bottom bar to show `SHIFT` functions (e.g. F1: Pack, F6: rename).
* **Fourth Press**: Restores the default F-key layout.

The panel rows always show what the active keymap binds to `F1`…`F12` with each modifier.

*Note: All shortcuts remain fully functional even if the bar is not visually showing them! For example, pressing `Ctrl+F3` sorts by name, and `Alt+F1` opens the left drive menu instantly.*

### 3.2 Live Modifier Tracking (via X11 Forwarding)
If you want the bottom bar to update dynamically when you hold down the physical `Ctrl` or `Alt` keys on your keyboard, you can enable **X11 Forwarding** on your SSH connection. **Pairee** will query your local X server to check the physical modifier key states.

Here are the recommended third-party client configurations to enable this:

#### 💻 Windows Host
* **MobaXterm (Recommended & Easiest)**:
  MobaXterm includes an integrated X server out-of-the-box. Simply create an SSH session, and X11 forwarding is configured automatically.
* **Windows Terminal / PowerShell / CMD (with VcXsrv)**:
  1. Download and install **VcXsrv** (or **Xming**).
  2. Launch **XLaunch** (VcXsrv) with:
     - *Multiple windows*
     - Display number: `0`
     - **Crucial**: Check **"Disable access control"** to allow connection permissions from your container/remote host.
  3. Connect using standard Windows OpenSSH client:
     ```cmd
     ssh -Y user@hostname -p port
     ```
* **PuTTY**:
  1. Expand **Connection** -> **SSH** -> **X11** in the settings tree.
  2. Check **"Enable X11 forwarding"**.
  3. Set **X display location** to `localhost:0`.
  4. Ensure you have an X Server like VcXsrv running in the background before connecting.

#### 🍎 macOS Host
* **XQuartz**:
  1. Download and install **XQuartz**.
  2. Open XQuartz, go to *Preferences* -> *Security*, and check **"Allow connections from clients"**.
  3. Connect using terminal:
     ```bash
     ssh -Y user@hostname -p port
     ```

#### 🐧 Linux Host
* Linux systems have native X11 support. Simply run:
  ```bash
  ssh -Y user@hostname -p port
  ```

---

## 🔌 4. Plugin Management Guide (User Guide)

Pairee features a built-in scripting engine based on the Lua programming language. To protect your system and file integrity, plugins run inside a secure, restricted sandbox execution environment.

### 4.1 Opening the Plugins Manager
Open the Plugin Manager by selecting **Top Menu Bar → Files → Plugin commands**. Its key is `F11` (the Standard preset gives it none).

The popup modal consists of two main tabs, which you can cycle through by pressing the **`Tab`** key:

---

#### Tab 1: Installed Plugins
Lists all the plugins installed in your local Pairee setup, the disabled ones included.

##### Status Badges:
* **`[M]` (Copied by hand):** The plugin folder was copied into the plugins folder by hand (as the plugin guide's "Testing your plugin locally" describes), so it is not in `plugins.lock`. It loads like any other plugin, starts untrusted (sandboxed) until you trust it with `t`, and can be enabled, disabled and uninstalled; it has no registry source, so it cannot be pinned and is never updated (`p` and `u` say so). Pairee does not add it to `plugins.lock`: that file only lists what Pairee installed and hashed, and `pairee plugin verify` keeps reporting such folders as never verified.
* **`[P]` (Pinned):** The plugin version is pinned. It will not be automatically updated when running global batch updates.
* **`[T]` (Trusted):** The plugin has been granted extended system permissions ("Trust Mode"). Untagged plugins run inside a strict sandbox without network or raw terminal command execution access.
* **`[-]` (Disabled):** The plugin is installed but not loaded; none of its code or hooks run.
* **`[▲]` (Update Available):** A newer version is available in the central registry. The tab opens at once from what is on disk, without contacting the registry, so this badge shows once the registry has been checked: by opening the Search tab, by pressing `r`, or by a check in the last 15 minutes. The details pane says *Not checked* until then.

##### Keyboard Shortcuts:
* **`c` / `C` / `Enter`:** Edit the highlighted plugin's settings: a form with a checkbox or field per setting (Space toggles, Enter saves, Esc cancels; Defaults restores the plugin's defaults). Values are checked against their type and applied at once.
* **`t` / `T`:** Toggle trust configuration status for the highlighted plugin.
* **`e` / `E`:** Enable or disable the highlighted plugin.
* **`s` / `S`:** Turn the global Secure Mode on or off for all plugins.
* **`r` / `R` / `Ctrl+R`:** Check the registry now for updates (fetches its index again).

Trust belongs to the code you trusted. When a plugin's code comes from a different source, its trust is reset and it runs sandboxed until you trust it again, and the install message (or a warning when Pairee starts or the Plugin Manager opens) says so: installing or updating it from the registry over a copy made by hand or installed locally, installing local code over a registry plugin, or replacing a registry plugin's folder by hand (it then shows as `[M]`). Updating a registry plugin from the registry keeps its trust.

Trust, enable and Secure Mode changes are saved and applied at once: Pairee reloads its plugins with the new settings. If `config.toml` cannot be read, plugins run in Secure Mode until it is fixed. Registry downloads are checked against the registry's minisign signatures: a file without a valid signature, or an index older than 30 days, is refused (`[security] registry_require_signature` and `registry_max_age_days` in `config.toml`).
* **`p` / `P`:** Toggle version pinning in `plugins.lock`.
* **`u`:** Update the selected plugin to the latest version in the background. A message box tells you when it is done (or why it failed).
* **`U`:** Update all unpinned plugins in a batch background operation.
* **`Del` / `d` / `D`:** Uninstall and permanently delete the selected plugin from your storage. For a plugin folder that is a link (a development copy linked into the plugins folder), only the link is removed.

---

#### Tab 2: Search Registry
Search and install new plugins directly from the official online Pairee registry branch repository. The registry index is downloaded (and its signature checked) when this tab is first opened, and reused for 15 minutes; installing and updating always download and check it again.

##### Keyboard Shortcuts:
* **`Ctrl+R`:** Download the registry index again (also after an error).
* **`/`:** Activate search query editing mode (the search block borders will highlight yellow to indicate you can type).
* **`Characters` / `Backspace`:** Modify the search input string.
* **`Enter`:** Ends typing and returns to the results list (the list is filtered as you type, from the index already downloaded). `Esc` clears the text instead.
* **`i` / `I`:** Install the highlighted search result plugin. Installation downloads and configures files in the background, showing a message box when done.

---

### 4.2 Plugin Developers
If you wish to write your own custom plugins, review safety rules, or submit to the official repository index, we invite you to enable **Developer Mode** in the Configuration panel (`F9` → **Options → Configuration**, tab 4: Language & Plugins). This will activate a third tab (**Developer Tools**) in the Plugins Manager and let you specify a custom plugins development path (`plugins_dev_dir`; by default the `plugins-dev` folder beside the plugins folder, never the plugins folder itself, so *Install Local* can copy a plugin from it).

#### Available Developer Tools:
* **Select Active Plugin (Option 0):** Opens an interactive modal selection list displaying all detected development plugins. It scans the default development directory (`plugins_dev_dir`) as well as the active directories of Panel 1 and Panel 2 for a `manifest.toml` file, letting you easily select the active target.
* **Initialize boilerplate (Option 1):** Generates a new plugin skeleton under your development directory containing baseline files (`manifest.toml`, `main.lua` and translations under `lang/en.toml`). Select it afterwards in Option 0; while a plugin is selected, this option is disabled.
* **Audit (Lint) (Option 2):** Checks the selected plugin's manifest, that `main.lua` exists, calls the sandbox does not allow (`os.execute`, `io.open`, `dofile`...) and suggested keys that a preset already uses. It does not check the Lua syntax.
* **Package (Option 3):** Prepares a local temporary clone of the official `plugin-registry` branch, validates metadata files, copies all plugin assets into the branch, appends/updates its index entry in the master `registry/index.toml` file (metadata only), and embeds the file list with SHA-256 hashes into the manifest copy. It also auto-assigns the MIT license and generates a license file if none is present. It also outputs the absolute path of the local registry cache where the plugin was packaged.
* **Install local development plugin (Option 4):** Copies the active development plugin directly into Pairee's runtime directory and registers it in the lockfile (`plugins.lock`). This makes it appear instantly in the "Installed Plugins" list (Tab 1) so you can execute and test it locally.
* **Submit plugin (GitHub PR) (Option 5):** Prompts for a commit description and initiates the submission process.
   - **With GitHub Token:** Pushes a new branch `plugin/<name>-<version>` and opens a Pull Request against `plugin-registry`: from your fork of `FittyAr/Pairee` (made automatically), or, if you own that repository or may push to it, from a new, unused branch of the repository itself. It never pushes to `plugin-registry`, `master` or `main`, so every submission is reviewed.
   - **Without GitHub Token (Manual):** Performs a local git commit in the temporary folder and prints the exact commands you need to run in your terminal to push and open the Pull Request manually.
   - **Security Note:** The token is shown as `*` while typed. It is never stored on disk or in environment variables; it is only held in memory during the PR transaction.
* **Open folders (Options 6 to 8):** Open the plugin folder (6), the package folder (7) or the submit folder (8) in the active panel.

For technical deep-dives:
* 📚 [**Plugin Developer Guide on GitHub**](https://github.com/FittyAr/Pairee/blob/master/docs/plugin-dev-guide.md)
* 🛠️ [**Plugin System Architecture & Technical Specifications**](https://github.com/FittyAr/Pairee/blob/master/docs/technical/plugin-system-design.md)
* 📂 [**Registry Distribution Specification**](https://github.com/FittyAr/Pairee/blob/master/docs/technical/plugin-registry-spec.md)

---

## 🧭 Sessions & Command Line

### Session restore
When **Restore last session** (`restore_session`, **Options → Configuration → Interface**, on by default) is enabled, Pairee saves the session to `session.toml` in the config folder on exit and reopens it at the next start: every tab of both panels (folder, archive, view, sort, filter, name, lock and the entry under the cursor), the tab shown on each side, the focused side, panel visibility and Quick View.

* A folder that no longer exists opens its nearest existing parent folder.
* Remote tabs (SFTP, FTP, WebDAV, S3) are saved by the name of their saved connection (never a password) and only reconnect when the tab is shown. If the connection is gone or fails, the tab stays on your home folder and a notice explains why. Connections that were not saved are restored as your home folder.
* A damaged `session.toml` is ignored (a copy is kept as `session.toml.bak` and a warning is logged).
* **Save setup** only stores the defaults (view, sort, panel visibility) used when there is no session to restore.

### Command-line arguments
```
pairee [--cwd-file <file>] [--print-cwd] [--no-mouse] [--standalone] [<left folder> [<right folder>]]
```
* `<left folder>` / `<right folder>` open in the shown tab of each panel, overriding the restored folders (other tabs are kept). A file opens its folder with the cursor on it.
* `--cwd-file <file>` writes the folder of the focused panel to `<file>` on exit (empty for remote panels), so a shell function can `cd` there.
* `--print-cwd` prints that folder to standard output on exit.
* `--no-mouse` starts without mouse capture, whatever the configuration says.
* `--standalone` opens Pairee in a new, dedicated console window.
* `--version` (`-V`) prints the installed version and exits.
* `--help` (`-h`) lists the options and the subcommands (`plugin`, `developer`, `keymap`); `pairee <subcommand> --help` lists the commands of each.

### Change the shell folder on exit
Add one of these functions to your shell profile and start Pairee with `p`:

```sh
# bash / zsh (~/.bashrc, ~/.zshrc)
p() {
  local tmp dir
  tmp="$(mktemp)"
  command pairee --cwd-file "$tmp" "$@"
  dir="$(cat -- "$tmp")"
  [ -n "$dir" ] && [ "$dir" != "$PWD" ] && cd -- "$dir"
  rm -f -- "$tmp"
}
```

```fish
# fish (~/.config/fish/functions/p.fish)
function p
    set tmp (mktemp)
    command pairee --cwd-file $tmp $argv
    set dir (cat -- $tmp)
    if test -n "$dir"; and test "$dir" != "$PWD"
        cd -- $dir
    end
    rm -f -- $tmp
end
```

```powershell
# PowerShell ($PROFILE)
function p {
    $tmp = New-TemporaryFile
    pairee --cwd-file $tmp.FullName @args
    $dir = Get-Content -Raw -LiteralPath $tmp.FullName
    if ($dir -and $dir -ne $PWD.Path) { Set-Location -LiteralPath $dir }
    Remove-Item -LiteralPath $tmp.FullName
}
```

---

## 📖 5. Advanced Integration Manuals

For complex modules, please consult their dedicated documentation guides:
* **Remote Connections (SFTP, FTP, FTPS, WebDAV, S3):** See [Remote Connections Manual](ssh_sftp.md).
* **Git Integration:** See [Git Integration Reference Manual](git_integration.md).
* **Detailed Configurations:** See [Configuration Settings Manual](configuration_details.md).
* **Keyboard Shortcuts Cheatsheet:** See [Keyboard Shortcuts Guide](keyboard_shortcuts.md).
* **Plugin Lua API:** See the [Plugin Lua API Reference](plugins.md) for the full `pairee.*` namespace (including the new `pairee.emit`, `pairee.confirm`, `pairee.input`, `pairee.which`, `pairee.notify`, `pairee.file_cache`, and `pairee.utils.*` from the M0 plugin system evolution).


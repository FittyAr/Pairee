# Pairee Plugin System — Technical Design Reference

> **Status: Implemented (reference).**  
> The Lua runtime, the sandbox, the registry CLI and the developer tools live in `src/plugin/`.  
> The current Lua API is in [api/lua/v1.md](../api/lua/v1.md); if this document and the code differ, the code wins.  
> What is still open is listed at the top of [plugin-roadmap.md](./plugin-roadmap.md).

---

## Table of Contents

1. [Overview](#1-overview)
2. [Architecture Diagram](#2-architecture-diagram)
3. [Module Layout](#3-module-layout)
4. [Design Patterns](#4-design-patterns)
5. [Plugin Commands in the Keymap](#5-plugin-commands-in-the-keymap)
6. [Plugin Types & Hooks](#6-plugin-types--hooks)
7. [API Surface Reference](#7-api-surface-reference)
8. [Concurrency & State Model](#8-concurrency--state-model)
9. [Debugging and Logging Engine](#9-debugging-and-logging-engine)
10. [Sandboxing, Trusted Mode, and Secure Mode Protection](#10-sandboxing-trusted-mode-and-secure-mode-protection)
11. [Plugin Localization (I18n)](#11-plugin-localization-i18n)
12. [Plugin Custom Settings](#12-plugin-custom-settings)
13. [Integrated F1 Help Documentation](#13-integrated-f1-help-documentation)
14. [Developer Mode Tools & Pull Request Submission TUI](#14-developer-mode-tools--pull-request-submission-tui)
15. [Registry, Directory Layout, and CLI Command Flow](#15-registry-directory-layout-and-cli-command-flow)
16. [Implementation Milestones](#16-implementation-milestones)

---

## 1. Overview

Pairee's plugin system allows community developers to extend the file manager's behavior without touching the Rust core. Plugins are written in **Lua** and loaded at startup by a `PluginManager` component.

**Key design decisions:**

- **`mlua`** (vendored Lua 5.4) is the embedding library. It integrates natively with Tokio for async execution.
- Plugin code **never blocks the rendering thread**. All plugin execution runs inside dedicated Tokio tasks.
- The Rust `AppState` is **never directly mutated** by plugins. Mutations flow through a typed request queue (`PluginRequest`).
- Plugin access to dangerous Lua standard libraries (`io`, `os`, `package`) is **blocked by default** and requires explicit user opt-in (`trusted = true`) in `config.toml`.
- A global, read-only configuration parameter **`secure_mode`** limits external commands to the ones each manifest declares and takes `io`, `package` and most of `os` away, even from trusted plugins. Pairee offers plugins no socket or HTTP API.
- A built-in developer suite (`pairee developer`, and a tab shown with `plugins_developer_mode = true`) creates, lints, packages (with a hash per file) and submits plugins. It does not format files or check the Lua syntax.

---

## 2. Architecture Diagram

```mermaid
graph TD
    subgraph "Configuration Layer"
        TOML["config.toml<br>settings and [plugins.name] tables"] --> PM
        LOCK["plugins.lock<br>hash mappings + version pins"] --> PM
    end

    subgraph "Plugin Manager — src/plugin/"
        PM["PluginManager<br>manager/"] --> LOADER["loader.rs"]
        PM --> REGISTRY["registry.rs"]
        PM --> SANDBOX["sandbox.rs"]
        PM --> DEV["developer_tool/"]
        PM --> UPDATER["updater/"]
    end

    subgraph "Lua Runtime — src/plugin/runtime/"
        LOADER --> LUA["mlua::Lua instance<br>standard.rs"]
        LUA --> BIND_APP["pairee.app"]
        LUA --> BIND_FS["pairee.fs"]
        LUA --> BIND_UI["pairee.ui"]
        LUA --> BIND_PS["pairee.ps"]
        LUA --> BIND_LOG["pairee.log"]
        LUA --> BIND_SYNC["pairee.sync / cx"]
        LUA --> BIND_MORE["Command, dialogs, emit, state,<br>image, clipboard, keymap..."]
    end

    subgraph "Plugin Code — ~/.config/FittyAr/Pairee/plugins/"
        LOADER --> P1["git.pairee/main.lua"]
        LOADER --> P2["fzf.pairee/main.lua"]
        LOADER --> P3["custom/main.lua"]
    end

    subgraph "App Integration"
        BIND_APP <-->|"PluginRequest queue (tokio::mpsc)"| APPSTATE["AppState"]
        BIND_SYNC -->|"Snapshot channel (oneshot)"| APPSTATE
        APPSTATE --> HOOKS["hooks.rs<br>events and pub/sub"]
        HOOKS --> P1
        HOOKS --> P2
    end

    subgraph "Ratatui Render Layer"
        APPSTATE --> DRAW["ui::mod.rs"]
        BIND_UI --> DRAW
    end
```

---

## 3. Module Layout

```text
src/plugin/
├── mod.rs, manager/        # load / reload, requests from Lua, dialogs, emit policy, cx snapshot, toggles
├── loader.rs, load_options.rs, sandbox.rs, limits.rs, workspace.rs   # VM creation, jail inputs, CPU and memory limits
├── annotations.rs          # --- @since / --- @sync
├── registry.rs, worker/    # loaded plugins; one worker task per plugin, previews
├── hooks.rs                # host events and pub/sub, with the recorded sender
├── command_policy/         # which programs, arguments and variables a plugin may use
├── commands_decl.rs, keyspec.rs   # [[commands]] and their suggested keys
├── failure.rs              # error boxes, at most one per plugin every 10 seconds
├── installed.rs, source.rs # what is in the plugins folder and where it came from
├── developer_tool/         # init, lint, package, submit
├── updater/                # registry download, signatures, lockfile, install, search
├── acceptance.rs           # loads tests/plugin_acceptance in cargo test
└── runtime/
    ├── standard.rs, composer.rs, settings.rs, i18n.rs, lua_json.rs, api_version.rs
    ├── bindings/           # one file or folder per pairee.* table (app, cx, dialogs, emit, fs/, process/, ui/, ...)
    └── types/              # cha, error, file, path, url (typed userdata)
```

Each file has a single responsibility, honoring the SRP rules in AGENTS.md.

---

## 4. Design Patterns

* **Strategy Pattern — Plugin Types as Dispatch Keys:** Plugins implement specific roles (`Previewer`, `Preloader`, `Hook`, `Command`) by defining corresponding methods in their returned Lua tables.
* **Observer Pattern — events:** `hooks.rs` sends each event to the worker task of every loaded plugin, which calls the functions it registered with `pairee.ps.sub`. The sender is recorded by Rust, never by Lua.
* **Command Pattern — Functional Plugins:** Plugins map names to `entry()` functions which are registered in the global execution registry.
* **Facade Pattern — `pairee.*` Globals:** The `pairee.*` tables act as a facade over Rust internals, exposing a clean API.
* **Flyweight / Snapshot Pattern — State Reads:** Plugins retrieve read-only state snapshots (`pairee.sync`) and send mutations through the typed request channel.

---

## 5. Plugin Commands in the Keymap

Plugins declare commands with suggested keys in `manifest.toml`
(`[[commands]]`, see the plugin guide §6). Each command is interned as
`Action::Plugin(id)` (`src/keybindings/plugin_commands.rs`) and joins the
panels keymap like a built-in action, so it gets sequences, `<leader>`,
which-key, the command palette and user overrides
(`"plugin.<name>.<command>"` in `keybindings.toml`).

The loader applies one suggestion layer per plugin, by plugin name, after the
preset and before the user's overrides. A suggestion layer never takes a
chord: a key the preset (or an earlier plugin) already uses, or one that
would hide or be hidden by a sequence, stays unbound and is reported in
`KeymapLoadReport::conflicts`. Loading or unloading a plugin raises a flag the
main loop checks to rebuild the keymap. `pairee.keymap.list()` /
`chord_for(id)` read a published copy of the live keymap, and
`pairee.emit(id)` queues any action for the main loop to run.

---

## 6. Plugin Types & Hooks

### Previewers
Called when a file is highlighted in the active panel. The plugin renders content into the preview pane.

```lua
local M = {}

function M:peek(job)
    local content = pairee.fs.read(tostring(job.file.url))
    return pairee.ui.Paragraph(content)
end

return M
```

### Lifecycle Hooks
React to app navigation events without rendering output.

```lua
local M = {}

function M:setup(opts)
    pairee.ps.sub("on_cd", function()
        local cwd = pairee.sync(function() return pairee.app.cwd() end)()
        pairee.log.info("Changed dir to: " .. cwd)
    end)
end

return M
```

### Functional Commands
Invoked explicitly via keybinding or user menus.

```lua
local M = {}

function M:entry(args)
    local result = pairee.fs.spawn("fzf", { "--height=40%" })
    if result.status == 0 and result.stdout ~= "" then
        pairee.app.cd(result.stdout:gsub("\n$", ""))
    end
end

return M
```

---

## 7. API Surface Reference

The full list, with stability and limits, is in
[api/lua/v1.md](../api/lua/v1.md); the plugin guide explains it with examples.
In short:

| Area | Bindings |
|------|----------|
| Panels | `pairee.sync` + `pairee.cx` (folders, selection, tabs, tasks, yanked files), `pairee.app.*`, `pairee.emit` |
| Dialogs | `pairee.notify`, `pairee.confirm`, `pairee.input`, `pairee.which` |
| Files | `pairee.fs.*`, `pairee.Path`, `pairee.Url`, `pairee.Cha`, `pairee.file_cache` |
| Processes | `pairee.Command` (trusted plugins) |
| Widgets | `pairee.ui.*`, `pairee.image.*`, `pairee.preview_code`, `pairee.preview_widget` |
| Events | `pairee.ps.sub/pub/unsub` |
| Data | `pairee.settings`, `pairee.state`, `pairee.t`, `pairee.rt`, `pairee.th`, `pairee.keymap` |
| Other | `pairee.log.*`, `pairee.clipboard`, `pairee.utils.*`, `pairee.Error` |

`pairee.app.confirm` and `pairee.app.input` are deprecated.

---

## 8. Concurrency & State Model

```
Main loop
    │
    ├── drains the PluginRequest queue (cd, focus, dialogs, emit, widgets, ...)
    │       └─ GetStateSnapshot → replies through a oneshot channel
    │
    ├── hooks::emit_event("on_cd" | "on_hover" | "on_key" | "on_mouse", payload)
    │       └─ one message to each plugin's worker task (dropped if its queue is full)
    │
    └── draws the frame (widgets from plugins are plain data; ui/ turns them into ratatui)

Worker task (one per plugin, with its own Lua VM)
    ├── runs setup, entry, peek, preload, seek and the event callbacks
    └── pairee.sync(fn) → asks for a snapshot, fills pairee.cx, then runs fn
```

Plugin methods run asynchronously: they may wait for dialogs, `sync`,
`sleep` or a command. The CPU watchdog counts only the time spent executing.

---

## 9. Debugging and Logging Engine

To allow robust plugin development, Pairee provides a unified error handling and console output architecture:

1. **Integrated Logs:** The `pairee.log` module routes messages directly to Pairee's log pipeline. The logs are captured and written to `~/.cache/FittyAr/Pairee/app.log`.
2. **Error Isolation:** If a plugin encounters a runtime exception (e.g. nil references, dividing by zero, type errors), it is captured at the `mlua` border in Rust. The event loop is unaffected. Pairee shows an error box with the plugin, the line and the message (at most one per plugin every 10 seconds) and writes the backtrace to the log.
3. **Following the log live:** run `tail -f ~/.cache/FittyAr/Pairee/app.log` in another terminal (the path on Linux).

---

## 10. Sandboxing, Trusted Mode, and Secure Mode Protection

Pairee implements a multi-layered, strict sandboxing and trust boundary to protect user environments from malicious or poorly written plugins.

### 10.1 The Lua Sandboxed VM (Untrusted Mode by Default)
When a plugin runs, its Lua environment is loaded into an isolated VM instance. By default, plugins are restricted to **Untrusted Mode** (`trusted = false`):

1. **Standard Library Filtering:** Only safe core libraries are loaded into the VM:
   * **Allowed:** `base` (excluding dangerous functions), `table`, `string`, `math`, `utf8`.
   * **Omitted and Blocked:** `io` (file operations), `os` (system environment, shell commands), `package` (module resolution mechanics), `coroutine`, and `debug` (VM introspection).
2. **Global Function Isolation:** Standard global functions that allow dynamic or arbitrary execution of code or file integration are stripped or disabled:
   * **Disabled:** `load`, `loadstring`, `dofile`, `loadfile`.
   * **Overridden `require`:** The global `require` function is custom-implemented by the Rust loader. It only allows importing relative Lua submodules located strictly inside the plugin's own installed folder, preventing access to system-wide scripts or modules.
3. **Execution Restrictions:** Any attempt to call `pairee.fs.spawn()` to run external processes immediately results in a runtime script error.

### 10.2 Trusted Mode (`trusted = true`)
For advanced plugins that need system integration (e.g., executing Git or running diagnostic tools), the user can opt-in to **Trusted Mode** in `config.toml` (`[plugins.<name>] trusted = true`):
* The VM is initialized with access to dangerous standard libraries (`io`, `os`, `package`) to allow loading external files and modules. In Secure Mode it is not (10.3).
* The plugin is permitted to invoke external processes using the `pairee.fs.spawn()` API.

### 10.3 Global Secure Mode (`secure_mode = true`)
To prevent even trusted plugins from stealthily exfiltrating data or stealing sensitive files, Pairee implements a global, immutable **Secure Mode** acting as an engine-level safeguard:
* **Activation:** Enabled via the main configuration file (`secure_mode = true` at the top level of `config.toml`).
* **Immutability:** The main configuration object is loaded as read-only by the Rust core; Lua scripts have no write access to this memory space and cannot disable Secure Mode.
* **Network:** Pairee has no socket or HTTP API for plugins, and network programs are on the deny list of commands. `pairee.fs` can read the remote connections the user has open in a panel (trusted plugins only, read-only in Secure Mode).
* **Process Spawning Allowlist:** `pairee.Command` and `pairee.fs.spawn()` go through `plugin::command_policy::CommandPolicy`. A program runs only if it is a bare name declared in the manifest (`[permissions] commands`), is not a shell / interpreter / network tool / command wrapper (hard deny list, also checked on the symlink target), and resolves through an absolute `PATH` entry (Windows: `.exe` / `.com` only). The resolved absolute path is executed. The deny list also covers build tools and package managers (`cargo`, `make`, `npm`, `pip`, `go`, `gcc`, ...), containers, debuggers and tracers, launchers (`xdg-open`, `open`, `wsl`) and tools that overwrite any path they are given (`cp`, `mv`, `dd`, `tee`, `rm`, `ln`, `install`, `rsync`, `scp`, `sftp`). `Command:cwd` must lie in the plugin's **write** jail, and the paths the common options of `tar`, `git` and `zip` make them write (`-C`, a created archive, a clone destination, ...) are jailed too (`command_policy::args::path_arguments`; best effort for those three tools). Children get a null stdin unless asked, `output()` is capped at 16 MiB per stream and timed out, and children are killed when their handle drops.
* **FS Boundary Sandboxing:** Under Secure Mode, file read/write operations through `pairee.fs` are restricted to the plugin's workspace and the user's configuration, cache and plugin folders. The workspace is the active panel's local folder (`plugin::workspace`, refreshed every tick), never the process launch folder; the user's home and filesystem roots are not workspaces. Pairee's config folder is read-only except the plugin's own data folder, `<data>/FittyAr/Pairee/plugin-data/<plugin name>` (the Linux path), which exists from the moment the runtime is bound.
* **Reloads:** each reload bumps a generation counter and a load that began earlier is refused at registration (`registry::register_plugin`), so a slow stale load cannot resurrect a plugin the user just disabled.

---

## 11. Plugin Localization (I18n)

To prevent third-party plugins from cluttering or requiring edits to Pairee's central localization codebase (`src/config/localization/`), plugins package their own translations using isolated TOML files:

### 11.1 File Structure
Each plugin maintains a `lang/` directory containing language files (named after their ISO 639-1 code):
```text
~/.config/FittyAr/Pairee/plugins/git.pairee/
├── manifest.toml
└── lang/
    ├── en.toml        # Default language translations
    └── es.toml        # Spanish translations
```

### 11.2 Resolution and Fallback Engine
When a translation is requested from the plugin, the translation engine uses the following resolution steps:
1. **User Locale:** Queries the active system locale configured in Pairee (e.g., `es`). If `lang/es.toml` exists, it looks up the key.
2. **Default Language Fallback:** If the key is missing in the user's locale, or the file `es.toml` is absent, the engine falls back to the plugin's `default_language` declared in `manifest.toml` (e.g., `lang/en.toml`).
3. **Key Identifier Fallback:** If the key is not found in the fallback file, it returns the raw key identifier wrapped in brackets (e.g., `"[messages.git_error]"`). This avoids empty UI text and indicates missing translation keys immediately during execution.

### 11.3 Translation Variable Interpolation
The global translation binding `pairee.t("key", { var = value })` parses strings and performs inline variables replacement (e.g., replacing `{status}` with the value passed in variables table).

---

## 12. Plugin Custom Settings

Pairee allows plugins to declare custom configuration parameters that are integrated automatically into the application's configuration user interface.

### 12.1 Settings Schema Declaration (`manifest.toml`)
Plugins declare their configurable properties under a `[settings_schema]` table in the manifest. Each setting specifies its name, type (`bool`, `string`, `integer` or `number`), default value, and user-facing description:
```toml
[settings_schema]
show_hidden = { type = "bool", default = false, description = "Show hidden VCS files" }
git_path    = { type = "string", default = "git", description = "Custom Git executable path" }
max_depth   = { type = "integer", default = 3, description = "Max directory recursion depth" }
```

### 12.2 Settings Form in the Plugin Manager
1. **Parsing:** `runtime::settings::specs` reads the plugin's `[settings_schema]` (sorted by key); `pairee.settings` uses the same reader, so the form and the plugin agree on types and defaults.
2. **Opening:** in the Plugin Manager (Installed tab) `c` or Enter pushes `PluginSettingsDialog` over the manager (one line in `dialog_list!`; state in `app/state/popup/plugin_settings.rs`, keys in `app/input_popup/plugin_menu/settings.rs`, painting in `ui/popup/plugin_menu/settings.rs`). A plugin without settings gets an Info message.
3. **Form Fields:** `bool` settings are checkboxes (Space); `string`, `integer` and `number` settings are text fields. The focused setting's `description` and default are shown under the rows. Buttons: Save, Defaults, Cancel; Enter on a row saves.
4. **Validation:** Save checks every value against its type (`Kind::accepts`); an invalid one is named in the error line and focused.

### 12.3 Value Persistence (`config.toml`)
Only the values that differ from the schema defaults are stored, as strings, in the user's `config.toml` under `[plugin_settings.<plugin_name>]` (`toggles::set_settings`, which saves through the host's config and reloads the plugins so the change applies at once):
```toml
[plugin_settings.git-status]
show_hidden = "true"
max_depth   = "5"
```

### 12.4 Lua API Access (`pairee.settings`)
The resolved settings values are loaded into the plugin's VM context as a read-only global table named `pairee.settings`. The script reads settings keys directly:
```lua
local is_hidden_visible = pairee.settings.show_hidden -- Returns true or false
local cmd = pairee.settings.git_path -- Returns "/usr/local/bin/git"
```

---

## 13. Integrated F1 Help Documentation

Plugins can provide user documentation that is automatically parsed and embedded within Pairee's main offline help system.

### 13.1 Structured Help Files
To keep the plugin workspace organized, help documentation files must reside inside a dedicated `help/` subdirectory, named after their ISO 639-1 language code (with `.md` extension):
```text
~/.config/FittyAr/Pairee/plugins/git.pairee/
├── manifest.toml
└── help/
    ├── en.md          # Default English help documentation
    └── es.md          # Spanish help documentation
```

### 13.2 Help UI Rendering (F1 Key)
1. **Pane Integration:** When a user presses `F1` to open the system help, the TUI displays a tabbed layout: "Core Help" and "Plugins Help".
2. **Documentation Listing:** Under "Plugins Help", the system lists all active plugins containing valid help files inside their `help/` directories.
3. **Markdown Rendering:** Selecting a plugin parses its markdown content (e.g. `help/en.md`) and renders it in a scrollable viewer panel, adapting heading colors and block formatting to the user's active TUI theme.

### 13.3 Document Fallback Resolution
The help parser queries the active system locale to select the correct documentation file:
* Checks for `help/<locale>.md` (e.g. `help/es.md`). If present, it loads it.
* Falls back to `help/<default_language>.md` (e.g. `help/en.md`) configured under `default_language` in `manifest.toml` if the localized file is absent.

---

## 14. Developer Mode Tools & Pull Request Submission TUI

Setting `plugins_developer_mode = true` in `config.toml` shows the Developer Tools tab in the plugin menu; the CLI commands below work without it:

### 14.1 CLI Developer Commands
`pairee developer <cmd>` (`src/run/dev_cli.rs`) acts on the current directory and does not require developer mode:
* `init <name>`: Creates a plugin from the `plugin-template` branch.
* `lint`: Checks the manifest and `default_language`, that `main.lua` exists, unsafe calls (`os.execute`, `io.open`, `os.system`, `dofile`, `loadfile`) in a plugin without `requires_trust`, and suggested keys per built-in preset.
* `package`: Runs the publication checks (14.2), resolves the license, copies the plugin into a local clone of `plugin-registry`, writes `sha256.sum` and the manifest `[files]` table there (the author's folder and manifest are never modified; a generated MIT `LICENSE` also goes to the copy only), and updates `registry/index.toml`. It does not detect languages or the plugin type: `languages` and `type` are taken from the manifest as written (`type` is ignored by Pairee).
* `submit`: `package`, then a local commit on the clone's `plugin-registry` branch and, with a GitHub token (typed without echo), a push to a new branch (of the official repository if the account may push there, else of its fork) and a pull request.

### 14.2 Publication Checks
`validate_for_publish` (`src/plugin/developer_tool/package/validate.rs`) stops at the first failure:
1. `manifest.toml` exists and parses.
2. The manifest's `icon` is a file that would be published (inside the plugin folder, not hidden, not a link) and a readable 256x256 or 512x512 image.
3. At least one screenshot is listed; each is a published file and a readable image of at least 640x480.
4. `main.lua` exists, every file name is one the installer's `safe_join` accepts (no Windows device names, trailing dots or spaces, names equal ignoring case), and the registry limits hold (1000 files, 16 MiB per file, 64 MiB in total).
5. Afterwards, before anything is fetched or written, `name` and `author` only use `[A-Za-z0-9_-]` (checked by `registry_plugin_dir`).

Translation coverage, key alignment, Lua syntax and UTF-8 encoding are not validated when packaging.

### 14.3 PR Submission
There is no metadata wizard: the manifest is taken as written, and nothing (language files, plugin category) is auto-detected. The submit flow (`submit.rs`):
1. **Commit:** the staged registry copy is committed on the `plugin-registry` branch of the local clone. A clone holding unsubmitted work is never reset or deleted by a later package, offline or not.
2. **PR automation (with a GitHub token):** the account is the token's (no fork URL is asked). The commit goes to a new branch, `plugin/<name>-<version>`, and Pairee opens a pull request to the official `plugin-registry` branch. If the account may push to `FittyAr/Pairee`, the branch is created there under the first unused name (`-2`, `-3`...), never replacing one; otherwise Pairee forks the repository, waits until the fork exists and pushes there, replacing that branch of the fork if an earlier attempt left it. A push to `plugin-registry`, `master` or `main` is refused before anything is sent, and a ref the server rejects is an error. Without a token it prints the manual commands.

---

## 15. Registry, Directory Layout, and CLI Command Flow

To simplify distribution, the registry distributes raw directory structures with hash checks:

* **Directory format:** Plugins are stored as raw folders in the registry branch under `registry/plugins/<shard>/<author>/<name>/` (`<shard>` is the lowercased first letter of the author, `_` for a non-letter). Only the **latest** version is kept there; there is no per-version folder.
* **Integrity verification:** The signed `manifest.toml` of that folder carries a `[files]` table with the SHA-256 of every other file. The installer downloads each file individually, validates its hash in memory and only then stages the install (`sha256.sum` is written for humans; the installer does not use it).
* **Plugin Management** (details in `plugin-registry-spec.md`, section 5):
  * `pairee plugin search <query>`: Searches the remote `index.toml` by name and description; blocked plugins are left out. Results show `[Hook]` when the index lists hooks and the supported languages (e.g., `[EN] [ES]`).
  * `pairee plugin list`: Inspect installed versions, trust settings, and list available updates.
  * `pairee plugin check-updates`: Query the registry branch to check for newer versions (never a lower one).
  * `pairee plugin update`: Reinstalls plugins with a newer version through the same checked, atomic install (including the `min_pairee` / `@since` checks).
  * `pairee plugin remove`: Removes the folder, the `plugins.lock` entry, the data folder and the `config.toml` entries.

---

## 16. Implementation Milestones

All of them are done. The table is kept as the original plan.

| Milestone | Deliverables |
|-----------|-------------|
| **M1 — Engine Foundation** | `mlua` dependency, `src/plugin/` skeleton, `PluginManager::init()`, sandbox |
| **M2 — Core API Bindings** | `pairee.app`, `pairee.fs`, `pairee.ui`, `pairee.ps`, `pairee.log` |
| **M3 — Hook System** | `on_cd`, `on_hover`, `on_key`, `on_mouse` |
| **M4 — Previewer Support** | Lua `peek()` / `seek()` routing through preview pane |
| **M5 — Keybinding Overlays** | Dynamic merge of shortcuts from `manifest.toml` |
| **M6 — Plugin Localization** | Isolated `lang/*.toml` file loading, fallback logic, `pairee.t()` bindings |
| **M7 — Plugin Settings** | manifest `[settings_schema]` parsing, config UI rendering, `pairee.settings` binding |
| **M8 — Integrated F1 Help** | `help/<locale>.md` markdown parsing and `F1` pane integration |
| **M9 — Developer Tools** | `pairee developer` CLI commands, TUI options, PR submission |
| **M10 — Registry CLI** | `pairee plugin` search/list (with badges), install, update, check-updates |
| **M11 — Registry Branch** | `plugin-registry` branch setup, directory layout, index, CI signing |
| **M12 — Community Docs** | Full public documentation published |

---

*See also: [plugin-registry-spec.md](plugin-registry-spec.md) for the registry branch layout and submission workflow.*
*See also: [plugin-dev-guide.md](../plugin-dev-guide.md) for how to write and submit a plugin.*

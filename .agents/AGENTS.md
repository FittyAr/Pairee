# Developer Guidelines for AI Agents (`AGENTS.md`)

This document establishes the architecture, design principles, and guidelines for any AI agent or developer modifying or extending the **Pairee** codebase. All changes must adhere strictly to these rules to maintain high modularity, testability, and cross-platform compatibility.

---

## 1. Core Principles

### Single Responsibility Principle (SRP) & Modularity
* **Rule:** Each source file (`.rs`) must perform exactly one, well-defined task. Monolithic "god files" are strictly prohibited. Very long files must be modularized into a module directory with a separate file per functionality.
* **Reasoning:** Prevents files from growing into unmaintainable giants. Makes code review, testing, and AI-driven modifications easy.
* **Example:** Instead of a single 3000-line `popup.rs`, structure it as a `popup/` directory with a `mod.rs` delegating to specialized files for each popup type/functionality (e.g. `prompts.rs`, `menus.rs`, `editor.rs`).

### Zero Hardcoding
* **Rule:** No magic numbers, default file paths, key names, user-facing strings, or color hex codes may be hardcoded in the core application logic.
* **Implementation:** 
  * Static text or layouts must be read from configurations or system defaults.
  * UI themes must be loaded from theme files.
  * Keybindings must go through the keybinding resolver.

### Separation of Core and UI (decoupled state)
* **Rule:** The filesystem layer, configurations, and core event loop must be independent of `ratatui`.
* **Reasoning:** Allows testing the application logic without a terminal backend (e.g., in unit tests). The UI layer should simply read the `AppState` and render it.

### Extensibility (Open/Closed Principle)
* **Rule:** New features (e.g., a new archive format extraction, new search tools, plugins) must be added by implementing traits or adding modules, without modifying existing core structures.
* **Pattern:** Use Rust traits to define plugin interfaces (e.g., a `Viewer` trait for the F3 viewer to support image thumbnails, hex dumps, or text viewing).

---

## 2. Directory & Module Structure

The project follows a strict modular structure. Ensure that new files are placed in their respective modules:

```text
Pairee/
├── Cargo.toml
├── .agents/
│   └── AGENTS.md                  # This file
├── keymaps/                       # Key binding presets (TOML, embedded)
├── lang/                          # UI texts: en.toml and es.toml (embedded)
├── syntax/                        # Syntax highlighting definitions (TOML, embedded)
├── xtask/                         # `cargo xtask`: developer actions, lint, release
├── tests/                         # Integration tests and plugin acceptance
└── src/
    ├── main.rs, lib.rs            # Thin entry point and the library it runs
    ├── launch_args.rs             # Command-line arguments
    ├── run/                       # Startup: builds AppContext and AppState
    ├── app/                       # Application loop & state orchestration
    │   ├── app/                   # Main event loop and background events
    │   ├── state/                 # Application state (panels, tabs, dialogs)
    │   ├── actions/               # Action handlers
    │   ├── input_popup/           # Key handlers of the dialogs
    │   ├── mouse/                 # Mouse router
    │   └── context.rs             # Runtime context (active config, themes, resolver)
    ├── config/                    # Config files management & serialisation
    │   ├── settings/              # General settings and their defaults
    │   ├── keybindings.rs         # Keybinding section of the configuration
    │   ├── theme.rs               # Styling themes
    │   ├── paths.rs               # Platform-specific path resolution
    │   └── localization/          # Translation lookup engine
    ├── keybindings/               # Keybinding mapping engine
    │   ├── actions.rs             # Logical application Action enum
    │   ├── embedded.rs            # Presets embedded from keymaps/
    │   ├── loader/                # Keymap TOML loading and validation
    │   └── resolver/              # Mapping crossterm events to logical actions
    ├── fs/                        # Filesystem operations
    │   ├── entry.rs, list/        # Entries, directory listing & filtering
    │   ├── vfs/                   # Panel source port (local, remote, archive)
    │   ├── ssh/, remote/          # SFTP; FTP, WebDAV and S3
    │   ├── archive/               # Archive formats
    │   ├── transfer/              # Transfer Engine (background jobs)
    │   └── watch/                 # Folder monitoring
    ├── ui/                        # TUI Rendering Components (Ratatui)
    │   ├── layout.rs              # Divides terminal into panels, header, footer
    │   ├── panel.rs, panel/       # Renders left/right file lists
    │   ├── cli.rs                 # Renders the command-line block
    │   ├── menu/                  # Renders top dropdown navigation
    │   ├── fkeys.rs               # Renders bottom F1-F12 shortcuts
    │   ├── popup/                 # Dialog windows
    │   ├── transfer/              # Transfer bar and panel
    │   └── theme_apply.rs         # Styles conversion from Config theme to Ratatui
    ├── terminal/                  # Raw terminal control, input listener, PTY
    ├── git/, plugin/, update/     # Git, Lua plugins, self-update
    ├── credential_prompt/, diff/, logging/, shell/, syntax/, telemetry/
    └── test_harness/, smoke_tests/  # Test builds only
```

---

## 3. Technology Stack & Selected Libraries

Do not implement standard functionality from scratch. Use these pre-selected libraries:

1. **Terminal UI & Drawing:** `ratatui` (Modern Rust TUI framework).
2. **Terminal Control & Events:** `crossterm` (Cross-platform backend for Windows/Linux terminal raw mode, resizing, and keyboard handling).
3. **Serialization:** `serde` with the `derive` feature. For config, use `toml` parsing.
4. **Platform Directories:** `directories` (base folders on Linux and macOS; on Windows `src/config/paths.rs` reads `%APPDATA%` directly).
5. **Asynchronous/Concurrency:** `tokio` (For background file operations, keeping the UI responsive during long-running tasks).
6. **Error Handling:** `thiserror` (for custom error enums in modules) and `anyhow` (for application-wide high-level error handling).
7. **Logging:** `tracing` and `tracing-subscriber`, with the `log` macros bridged (writing debug/error info to an `app.log` file in the user cache directory).

---

## 4. Coding Patterns & Constraints

### Keybinding Resolution Pattern
Keyboard event handling must flow as follows:
```
crossterm::event::KeyEvent 
    ──> [KeybindingResolver::resolve(key_event)] 
    ──> keybindings::actions::Action 
    ──> [app::actions::handle_action(state, action, context, terminal_backend)]
```
*No raw keyboard matching in the UI components.*

### Background Task Pattern
For long-running file system operations (like Copy or Move):
1. **Initiate:** `app::transfer_submit::submit_job` hands the job to `TransferEngine` (`fs::transfer`), which runs it in a Tokio task.
2. **Progress:** The job sends `TransferEvent`s (e.g. files completed, bytes copied) through a tokio mpsc channel.
3. **Render:** `process_transfer_events` applies them to `AppState`, and `ui::transfer` draws the transfer bar or panel.
4. **Complete:** A final event sets the job status and the UI refreshes the directory listing.
*Never block the main rendering thread.*

### Cross-Platform Path Handling
* Always use `std::path::Path` and `std::path::PathBuf`.
* Never hardcode path separators (use `/` or path methods which resolve automatically on Windows and Linux).
* Use `fs::canonicalize` carefully (behaves differently with UNC paths on Windows).

### Strict Dead Code & Warning Policy
* **Rule:** Never use `#[allow(dead_code)]`, `#[allow(unused)]`, or similar attributes to silence compiler warnings about unused fields, variables, or variants.
* **Requirement:** If a field or variant is unused, you must fully implement its functionality (e.g. ensuring all variant actions or popups are rendered/matched) or delete the unused code if it is obsolete. Warnings must be resolved, not bypassed.

### Localization & Centralized Strings Policy
* **Rule:** Do not hardcode strings inside UI rendering files or pass fallback translations directly at the translation call site (e.g. `t("key", "fallback")` is prohibited).
* **Implementation:** 
  * All default English user-facing texts must be centralized in `lang/en.toml` (`[translations]`), with the same keys in `lang/es.toml` (checked by `scripts/check_translations.py`).
  * Translate texts using `t("key")`.
  * Do not automatically write or generate translation TOML files inside the application's configuration directory at runtime. They must be supplied from the installer or project directory (`lang/` folder).

### Configuration Directories
* **Rule:** On Windows systems, the application must use `%APPDATA%` directly (typically `Roaming/FittyAr/Pairee/config` and `Roaming/FittyAr/Pairee/cache`) for storing system-wide config and logs, ensuring a shared folder structure. Do not use local AppData or add extra levels of nested project directories.
* **Linux/macOS:** the same shared `FittyAr/Pairee` folder under each base folder: `$XDG_CONFIG_HOME`, `$XDG_CACHE_HOME` and `$XDG_DATA_HOME` on Linux; `~/Library/Application Support` and `~/Library/Caches` on macOS. `install.sh` puts the program in `~/.local/lib/FittyAr/Pairee` with a `~/.local/bin/pairee` link. Every path comes from `src/config/paths.rs`, which also moves the folders of the previous layout into place (never deleting them).

---

## 5. Verification Requirements

Before submitting code, verify:
1. **Compilation:** `cargo check` and `cargo build` run cleanly on both target systems (or cross-compilation is simulated).
2. **Formatting & Lints:** Code must pass `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
3. **Testing:** Unit tests must be written for all non-UI components (e.g., config loading, keybinding resolution, path calculations). Run `cargo test`.

---

## 6. Required Agent Customizations & Skills

To ensure consistent project maintenance, the agent must check and apply the relevant skills located in the `.agents/skills/` directory.

* **Documentation & Changelog updates:** After any code modification, feature addition, or bug fix, you **must** load and follow the instructions in the `changelog-helper` skill at [skills/changelog-helper/SKILL.md](skills/changelog-helper/SKILL.md) to log your changes in [docs/UNRELEASED.md](../docs/UNRELEASED.md) before concluding.
* **Localization & Text changes:** When adding or modifying user-facing text, you **must** load and follow the instructions in the `localize-helper` skill at [skills/localize-helper/SKILL.md](skills/localize-helper/SKILL.md) to ensure zero hardcoding.
* **Configuration & Settings changes:** When adding or modifying user configuration settings, you **must** load and follow the instructions in the `settings-helper` skill at [skills/settings-helper/SKILL.md](skills/settings-helper/SKILL.md).

---

## 7. Idioma de los Artefactos de Planificación

Los siguientes artefactos generados por el agente durante el proceso de planificación y ejecución de tareas **SIEMPRE deben estar redactados en español**, sin excepción:

| Artefacto | Nombre de archivo típico |
|-----------|--------------------------|
| **Plan de Implementación** (`implementation_plan.md`) | `implementation_plan.md` |
| **Lista de Tareas** (`task.md` / `task_list.md` / `task_plan.md`) | `task.md` |
| **Resumen de Cambios** (`walkthrough.md`) | `walkthrough.md` |

* El español debe aplicarse tanto al contenido narrativo como a los títulos de secciones, descripciones de cambios, preguntas abiertas y notas de verificación.
* El código fuente, nombres de variables, comandos de terminal y fragmentos de código permanecen en inglés (como es estándar en el desarrollo de software).
* Las alertas Markdown (p. ej. `> [!NOTE]`, `> [!IMPORTANT]`) y los bloques de código se redactan con su contenido en español, pero manteniendo la sintaxis técnica en inglés.

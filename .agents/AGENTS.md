# Pairee: guidelines for AI agents

Rules for any agent or developer changing Pairee, a dual-panel terminal file
manager in Rust for Linux, macOS and Windows. This is the only file with
project rules: other agent files (`CLAUDE.md` at the root) just load it.
[CONTRIBUTING.md](../CONTRIBUTING.md) has the setup, the commands and the
release process; [docs/README.md](../docs/README.md) indexes the design docs.

---

## 1. Core principles

* **Single responsibility.** Each `.rs` file does one well-defined task. No
  "god files": split a long file into a module directory with one file per
  functionality (`popup/mod.rs` delegating to `prompts.rs`, `menus.rs`...).
* **Zero hardcoding.** No magic numbers, default paths, key names, user-facing
  strings or color codes in the application logic. Texts come from `lang/`,
  styles from theme files, keys from the keybinding resolver, the rest from
  the settings.
* **Core apart from UI.** The filesystem layer, the configuration and the
  event loop do not depend on `ratatui`, so they are tested without a
  terminal. The UI reads `AppState` and renders it.
* **Open for extension.** Add features (archive formats, viewers, search
  tools, plugins) as trait implementations or new modules, not by modifying
  the existing core structures.

## 2. Where things go

```text
.agents/skills/        Skills of section 6
keymaps/ lang/ syntax/ Key presets, UI texts (en, es), highlighting (TOML, embedded)
help/ docs/            In-app help (F1); developer documentation
xtask/                 `cargo xtask`: developer actions, lint, release
fuzz/                  cargo-fuzz targets (a workspace of its own)
tests/                 Integration tests and plugin acceptance
src/
  main.rs, lib.rs      Thin entry point and the library it runs
  launch_args.rs       Command-line arguments
  run/                 Startup: builds AppContext and AppState
  app/                 Application loop and state
    app/               Main event loop and background events
    state/             Panels, tabs, dialogs
    actions/           Action handlers
    input_popup/       Key handlers of the dialogs
    mouse/             Mouse router
    context.rs         Runtime context (configuration, themes, resolver)
  config/              Configuration: settings/, theme.rs, paths.rs, localization/
  keybindings/         Action enum, embedded presets, loader/, resolver/
  fs/                  list/, vfs/ (panel sources), ssh/, remote/ (FTP, WebDAV,
                       S3), archive/, transfer/ (background jobs), watch/
  ui/                  Ratatui rendering: layout, panel/, menu/, popup/, transfer/
  terminal/            Raw mode, input listener, PTY
  git/ plugin/ update/ Git, Lua plugins, self-update
  credential_prompt/ diff/ logging/ shell/ syntax/ telemetry/
  test_harness/ smoke_tests/   Test builds only
```

## 3. Libraries

Use these instead of writing the functionality again:

| Need | Library |
|---|---|
| Terminal UI | `ratatui` |
| Raw mode, resize, keyboard and mouse events | `crossterm` |
| Serialization, configuration | `serde` (`derive`), `toml` |
| Base folders on Linux and macOS | `directories` |
| Background work | `tokio` |
| Errors | `thiserror` in modules, `anyhow` at application level |
| Logging | `tracing`, `tracing-subscriber` (the `log` macros are bridged), to `app.log` in the cache folder |

## 4. Patterns and constraints

### Keys

```text
crossterm KeyEvent -> KeybindingResolver::resolve -> keybindings::actions::Action
  -> app::actions::handle_action(state, action, context, terminal_backend)
```

No raw key matching in UI components.

### Background tasks

Never block the main rendering thread. For long file operations:

1. `app::transfer_submit::submit_job` hands the job to `TransferEngine`
   (`fs::transfer`), which runs it in a Tokio task.
2. The job sends `TransferEvent`s through a tokio mpsc channel.
3. `process_transfer_events` applies them to `AppState`; `ui::transfer` draws
   the transfer bar or panel.
4. A final event sets the job status and the listing is refreshed.

### Paths

* Always `std::path::Path` and `PathBuf`; never hardcode separators.
* Careful with `fs::canonicalize`: on Windows it returns UNC paths.
* Every configuration, cache and data path comes from `src/config/paths.rs`:
  * **Windows:** `%APPDATA%` read directly (`Roaming/FittyAr/Pairee/config`
    and `.../cache`). No Local AppData, no extra nested project folders.
  * **Linux:** `FittyAr/Pairee` under `$XDG_CONFIG_HOME`, `$XDG_CACHE_HOME`
    and `$XDG_DATA_HOME`.
  * **macOS:** `FittyAr/Pairee` under `~/Library/Application Support` and
    `~/Library/Caches`.
  * It also moves the folders of the previous layout into place, never
    deleting them.
* `install.sh` puts the program in `~/.local/lib/FittyAr/Pairee`, with a
  `~/.local/bin/pairee` link.

### Dead code and warnings

Never silence unused code with `#[allow(dead_code)]`, `#[allow(unused)]` or
similar. Finish the functionality or delete it: warnings are resolved, not
bypassed.

### Texts

* User-facing texts live in `lang/en.toml` (`[translations]`), with the same
  keys in `lang/es.toml`, and are read with `t("key")`. No fallback at the call
  site: `t("key", "fallback")` is prohibited.
* The application never writes translation files to the configuration folder
  at run time: they come from the installer or from `lang/`.

## 5. Verification

Before committing code:

```sh
cargo xtask lint                                        # rustfmt, typos, translations, help
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

* Non-UI components (configuration, key resolution, paths...) need unit tests.
* The code must build on Linux, macOS and Windows; CI (`check.yml`) covers the
  systems you cannot build on.
* Never run tests or manual checks against the user's real configuration
  folder.
* Documentation-only changes need `cargo xtask lint` only.

## 6. Skills

Read the skill's `SKILL.md` and follow it **before** the matching work:

| When | Skill |
|---|---|
| After any feature, fix or other user-visible change: log it in [docs/UNRELEASED.md](../docs/UNRELEASED.md) | [changelog-helper](skills/changelog-helper/SKILL.md) |
| Adding or changing user-facing text | [localize-helper](skills/localize-helper/SKILL.md) |
| Adding or changing settings | [settings-helper](skills/settings-helper/SKILL.md) |
| Writing, reviewing or refactoring Rust | [rust-best-practices](skills/rust-best-practices/SKILL.md) |

## 7. Finishing a task

When the task of a conversation is done and verified (section 5), do all of
this **without asking**, so that the development disk does not fill up:

1. **Commit** everything that belongs to the task.
2. **Integrate it into the main branch** (`master`) and **push**. No force
   push; if `master` moved, update from it and verify again.
3. **Delete the branches** of the task, local and remote, once `master`
   contains them.
4. **Remove unused worktrees** (`git worktree remove`, then
   `git worktree prune`).
5. **Delete the builds**: `cargo clean`, `fuzz/target/`, and the temporary
   files, containers and packages the task created.

Limits:

* Before deleting, check that nothing is lost: keep and report any branch or
  worktree with uncommitted changes or commits missing from `master`, and any
  that another conversation or a running process is using.
* Never delete `master`, `gh-pages`, `plugin-registry` or `plugin-template`:
  they are permanent. Branches of open pull requests stay until those are
  merged or closed.
* Releases, tags and changes to other repositories need their own request.

## 8. Idioma de los artefactos de planificación

El plan de implementación (`implementation_plan.md`), la lista de tareas
(`task.md`, `task_list.md`, `task_plan.md`) y el resumen de cambios
(`walkthrough.md`) se redactan **siempre en español**: títulos, texto,
preguntas abiertas, notas de verificación y el contenido de las alertas. El
código, los nombres de variables, los comandos y la sintaxis de Markdown
(`> [!NOTE]`) quedan en inglés.

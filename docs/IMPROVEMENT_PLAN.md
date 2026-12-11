# Pairee — Plan de Mejora y Seguimiento

> **Versión base:** 0.7.2 (indicadores actualizados a 0.15.0)  
> **Fecha de inicio:** 2026-08-12  
> **Rama de trabajo:** `master`  
> **Objetivo:** elevar calidad, arquitectura, CI, tests y DX sin archivos monolíticos, usando patrones de diseño modernos.

Este documento es la **fuente de verdad del progreso**. Cada ítem usa checkbox:

- `[ ]` pendiente  
- `[x]` completado (con commit referenciado cuando aplique)

Actualizar este archivo **entre tarea y tarea**, junto con commit + push.

---

## 1. Resumen ejecutivo

**Pairee** es un gestor de archivos dual-panel en Rust, con TUI (`ratatui`/`crossterm`), operaciones async, motor de transferencias, Git, SSH/SFTP, plugins Lua, auto-update y empaquetado multiplataforma.

### Indicadores (baseline → actual)

| Indicador | Baseline (2026-08-12) | Actual |
|-----------|----------------------|--------|
| Fuentes Rust | ~316 archivos, ~44 700 LOC | **1041 archivos, ~166 400 LOC** (`src` + `tests`, 2026-12-11, v0.15.0) |
| Tests | 115 unitarios; `tests/` vacío | **2445 tests** (2385 unitarios, incl. smoke TUI, + 37 de integración y 23 de xtask; `cargo test --workspace -- --list` en Linux, 2026-12-11) |
| Binario release | ~15.6 MB | ~34 MB en Linux x64 (~15 MB comprimido en la release 0.15.0) |
| Idiomas UI | EN + ES | sin cambio |
| Rama default | `master` | CI alineado a `master`/`main` |
| Clippy crate-level | `#![allow(clippy::all)]` | **eliminado**; `-D warnings` OK; `too_many_lines` (100) activo, sin `allow` |
| Duplicación (jscpd, ≥8 líneas) | 6.68 % (`dee133e`) | **0.73 %** (59 pares, ninguno > 15 líneas; medida el 2026-10-08, sin repetir desde entonces) |
| CI check branches | solo `main` (incorrecto) | **`master` + `main` + matrix OS** |

### Prioridades

| P | Tema | Estado |
|---|------|--------|
| P0 | CI / Clippy / docs / limpieza | **Hecho** (Fase A) |
| P1 | Transfer Engine unificado + sin legacy progress | **Hecho** (Fase B) |
| **P1** | **Input (`keybinds` / which-key) + scrollbars + anti-glitch TUI** | **Hecho** (Fase F; overlay which-key sobre `keybinds`) |
| P1 | Partir God objects (`AppState`, `PopupType`) | **Hecho** (Fase C; `src/lib.rs`) |
| P1 | Tests de integración + cobertura | **Hecho**: 83.5 % de líneas en CI (2026-12-11), con mínimo exigido del 68 % |
| P2 | Roadmap plugins (G1–G14) | **Hecho** (API Lua 1.3.0). Queda abierto: `realtime` en `pairee.input`, más eventos (G10) y retirar la API 1.0 (M5) |
| P3 | Feature flags, i18n extra, onboarding | **Hecho** (palette, onboarding, flags, threat, i18n, fuzz, macOS CI) |

---

## 2. Principios de diseño (obligatorios en este plan)

Aplicar en **todo** refactor nuevo:

| Principio / patrón | Aplicación en Pairee |
|--------------------|----------------------|
| **SRP + módulos finos** | Un archivo = una responsabilidad. Prohibido crecer >500 LOC; partir en directorio. |
| **Separation of Concerns** | Core (`fs`, `config`, domain) sin `ratatui`. UI solo lee estado y emite acciones. |
| **Command** | `Action` / handlers por comando; sin lógica de negocio en widgets. |
| **Strategy** | Backends de transferencia (local, SSH), presets de keybindings, hash algorithms. |
| **Facade** | `TransferEngine`, `PluginManager` como fachadas estables. |
| **Observer / Event bus** | Unificar canales `Option<Receiver>` en eventos tipados. |
| **State / Dialog stack** | Reemplazar mega-enum `PopupType` por stack de diálogos tipados. |
| **Repository** | Persistencia (settings, history, plugins.lock) detrás de APIs claras. |
| **Builder** | Jobs de transfer, opciones de copia, manifests de plugin. |
| **Ports & Adapters** | FS/SSH/Git como puertos; implementaciones intercambiables. |
| **Fail-safe defaults** | `Result` + logging; sin `unwrap` en paths de usuario. |

Referencias internas: [`.agents/AGENTS.md`](../.agents/AGENTS.md), skill `rust-best-practices`.

---

## 3. Fortalezas a preservar

- [x] Producto diferenciado (dual-panel + Rust + plugins + Git + SSH + transfer)
- [x] Modularización parcial (`fs_ops/`, `transfer/`, `plugin/runtime/bindings/`)
- [x] Auditorías de seguridad recientes
- [x] Sandbox de plugins + secure mode
- [x] i18n centralizada EN/ES
- [x] Distribución (installers, deb/rpm, winget, MSIX, SHA-256)
- [x] Skills de agentes (changelog, settings, localize)

---

## 4. Fase A — Higiene P0 (máximo ROI)

### A.1 Plan de seguimiento y docs de control

- [x] Crear `docs/IMPROVEMENT_PLAN.md` (este archivo)
- [x] Entrada en `docs/UNRELEASED.md` por cambios user-facing / DX relevantes

### A.2 CI/CD

- [x] `check.yml`: triggers en `master` (y `main` por compat)
- [x] Matrix de tests y clippy: `ubuntu-latest` + `windows-latest` + `macos-latest`
- [x] Job MSRV: `cargo check --all-targets --locked` con el `rust-version` leído de `Cargo.toml`
- [x] `cargo doc --no-deps` con `RUSTDOCFLAGS=-D warnings`, chequeo `typos` (`_typos.toml`) y umbral mínimo de cobertura (`cargo llvm-cov --fail-under-lines`)
- [x] Alinear actions a Node 24 (`checkout@v7`, `FORCE_JAVASCRIPT_ACTIONS_TO_NODE24`)
- [x] Job policy: fallar si reaparece `#![allow(clippy::all)]` en `src/main.rs`
- [x] (Opcional) `cargo deny` / audit de dependencias — `deny.toml` + job CI (`EmbarkStudios/cargo-deny-action@v2`)

### A.3 Clippy / formato / MSRV

- [x] Eliminar `#![allow(clippy::all)]` de `src/main.rs`
- [x] Añadir `rustfmt.toml` y `clippy.toml` (sin monolitos de config)
- [x] Declarar `rust-version` en `Cargo.toml` (entonces `1.93`, por `sevenz-rust2`; hoy `1.99`)
- [x] Corregir lints hasta `cargo clippy --all-targets -- -D warnings`
- [x] Actualizar README (MSRV y badge; hoy 1.99+)

### A.4 Documentación alineada a la realidad

- [x] Arreglar enlaces rotos en `README.md` / `README.es.md` (`help/en/...`, `help/es/...`)
- [x] Actualizar árbol de estructura del proyecto en README
- [x] Reemplazar `docs/README.md` por **índice de docs con estado**
- [x] Banner de estado en `plugin-system-design.md` (Partial / Implemented)
- [x] Banner de estado en `transfer-engine-design.md` (Implemented / Partial)
- [x] README: plugins ya no “solo Planned”

### A.5 Limpieza de archivos obsoletos

- [x] Eliminar directorios temporales `.tmp*` del workspace
- [x] Reemplazar `.gitignore` heredado de rustc por uno propio de Pairee
- [x] Eliminar `example/reference` local (referencia yazi; gitignored)
- [x] No borrar assets de producto (`descript.ion`, manifests, help)

### A.6 Tests mínimos de red

- [x] Primer test de integración en `tests/` (settings TOML + temp isolation)
- [x] Verificar CONTRIBUTING (fmt/clippy/test) sigue válido

**Fase A: completa** (incluye `cargo deny`).

---

## 5. Fase B — Unificación del Transfer Engine (P1) ✅ cerrada

**Patrones:** Strategy (`backend/local` + `backend/ssh` + `backend/ops_jobs`), Facade (`submit_simple` / `submit_apply_command`), Builder (`options_from_settings`), Observer (`TransferEvent`), cooperative cancel (`AtomicBool` + `ensure_not_cancelled`).

**Decisión de diseño:** copy/move/delete/wipe/compress/extract/**apply-command** comparten **una** UI de trabajos (cola, minimizar, log, cancel). Beta: se eliminó el stack legacy (`ops_worker` spawns, `progress_rx`, modal `CopyProgress`).

- [x] Backends Strategy: local, SSH, ops_jobs (wipe/compress/extract/**ApplyCommand**)
- [x] UI unificada Transfer Engine (sin modal de progreso paralelo)
- [x] **Apply command** en engine (`shell_template` + `%f`)
- [x] **Cancel mid-archive** cooperativo en zip/tar/7z nativo + kill del 7z externo
- [x] Eliminado `src/fs/ops_worker/`, `apply_cmd` spawn, `CopyProgress`, `progress_rx`, `BackgroundOpContext`
- [x] Tests + clippy verdes
- [x] SSH wipe/compress/extract/apply: no soportados (explícito)

### 5.1 Inventario de paths

| Capacidad | Path | UI |
|-----------|------|-----|
| Copy/Move/Delete local+SSH | `backend::{local,ssh}` | Transfer panel |
| Wipe / Compress / Extract / Apply | `backend::ops_jobs` | Transfer panel |

### 5.2 Layout post-split de `worker/`

| Archivo | Rol | ~LOC |
|---------|-----|------|
| `worker/mod.rs` | Facade: `TransferWorker::run` | ~129 |
| `worker/scan.rs` | Fase escaneo → `ScanOutcome` | ~163 |
| `worker/delete_phase.rs` | Delete / recycle | ~205 |
| `worker/copy_phase.rs` | Copy/move, conflictos, verify | ~460 |
| `worker/destination.rs` | `is_destination_parent_dir` | ~59 |
| `worker/fs_helpers.rs` | recycle bin + make writable | ~116 |
| `worker/speed.rs` | reporter de velocidad (DRY) | ~43 |
| `worker/tests.rs` | test move tree | ~54 |

---

## 6. Fase F — Input moderno, scrollbars y estabilidad TUI (P1) ✅ cerrada salvo el pase manual

> Objetivo: simplificar atajos, mejorar discoverability, scrollbars correctos y eliminar glitches gráficos en Windows/Linux.  
> Referencias de estudio: crates `keybinds`, `ratatui-which-key`, `tui-scrollbar`; y patrones del repo [xai-org/grok-build](https://github.com/xai-org/grok-build) (clon temporal de análisis, no se vendoría en Pairee).

### 6.1 Decisión: `keybinds` vs `ratatui-which-key` (juntos o uno)

| Criterio | [`keybinds`](https://crates.io/crates/keybinds) | [`ratatui-which-key`](https://crates.io/crates/ratatui-which-key) |
|----------|--------------------------------------------------|-------------------------------------------------------------------|
| Rol | Dispatcher/parser/generator de atajos (agnóstico de UI) | Keymap + routing por **scope** + popup estilo Neovim which-key |
| Config TOML/serde | Sí (feature `serde`) | API de builder en código; strings tipo `"<c-c>"`, secuencias |
| Secuencias multi-tecla | Sí (`Ctrl+x Ctrl+s`, timeout) | Sí (árbol de secuencias + groups) |
| Scopes (panel vs popup vs insert) | Manual (capas de `Keybinds`) | Nativo (`Scope`) |
| UI discoverability | No (solo lógica) | Popup which-key integrado |
| Crossterm | Feature opcional; **no** reemplaza el event loop | Feature `crossterm`; consume `KeyEvent` / `Event` |
| Licencia | MIT | **LGPL-3.0-or-later** (compatible con GPL-3, pero hay que documentar) |
| Encaje Norton/Far | Excelente para F-keys + config usuario | Excelente si añadimos leader/secuencias y ayuda contextual |

#### Recomendación oficial para Pairee

**Opción A (recomendada): `keybinds` como sistema único de atajos.**

1. Sustituye `src/keybindings/{resolver,preset}` y el string-matching casero de `key_event_to_string`.
2. Crossterm **sigue** capturando eventos de terminal (raw mode, resize, mouse, paste); **deja de “ser” el mapa de atajos**. El flujo queda:

   ```text
   crossterm Event → (KeyPress) → keybinds::Keybinds::dispatch → Action → handlers
   ```

3. Presets Norton/Vim/Modern = tablas `keybinds` cargadas desde TOML (`keybinds` + `serde`).
4. Command palette y F-key bar leen el **mismo** registro de bindings (una sola fuente de verdad).
5. **No** montar un segundo keymap paralelo.

**¿Y `ratatui-which-key`?**

- **No usarlo junto a `keybinds` como dos keymaps completos** (doble verdad, scopes duplicados, peor mantenimiento).
- **Opcional en fase posterior (F.3):** evaluar which-key **solo** si queremos popup de leader/secuencias *después* de migrar a `keybinds`, **o** migrar el input entero a which-key y **no** usar `keybinds`.
- Si en el futuro se prefiere which-key solo: conviene cuando el producto priorice leader-keys y ayuda contextual tipo modal over F-keys clásicas. Hoy Pairee prioriza las teclas de función y los presets de teclado → **`keybinds` primero**.

**Resumen:** implementar **`keybinds` obligatorio**; `ratatui-which-key` **no** en el primer PR (salvo spike de 1 día que demuestre que puede reemplazar todo el stack sin dualismo).

### 6.2 Checklist — keybinds (F.1)

**Problemas que resolvemos (historial Pairee):**

| Problema | Antes | Ahora |
|----------|-------|--------|
| Atajos imposibles (`Ctrl+rj`) | Se aceptaban como strings opacos | **`keybinds` parse → error** (`KeymapLoadReport`) |
| Mismo chord en dos acciones | Last-wins silencioso en `HashMap` | **Conflicto detectado y rechazado** |
| Presets Norton / Vim / VSCode | HashMap monolítico + TOML a medias | **TOML validado** (`keymaps/*.toml` + embed) |
| Crossterm como “mapa” | `key_event_to_string` casero | Crossterm = eventos; **mapa = `keybinds`** |

- [x] Añadir dependencia `keybinds` (`crossterm` + `serde`)
- [x] Loader con validación: parse de chords + detección de duplicados (`loader.rs`)
- [x] Migrar resolver → `Keybinds::dispatch` / `would_trigger`
- [x] Presets Norton / Neovim / VSCode desde TOML (embed + disco)
- [x] Rechazar custom bindings inválidos o en conflicto (log + no insertar)
- [x] Mantener F1–F10 vía `resolve_for_key_string` / inverse map
- [x] Tests: impossible chord, duplicate, norton core keys
- [x] Slim `preset.rs` (solo `parse_action_name` + TOML embed)
- [x] UI de settings que muestre errores de keymap al usuario (hoy log) — Interface + overlay
- [x] Migración documentada de aliases `Gray+` → `Plus` (ya mapeados en loader) — help EN/ES + rustdoc

### 6.3 Checklist — `tui-scrollbar` (F.2)

Crate: [`tui-scrollbar`](https://crates.io/crates/tui-scrollbar) (Joshka / tui-widgets). Grok Build ya lo usa en pager-render y textarea.

- [x] Añadir `tui-scrollbar` al `Cargo.toml` (alineado a `ratatui` 0.30; MSRV 1.88)
- [x] Integrar en paneles con scroll real:
  - [x] Help F1 / markdown reader
  - [x] Viewer F3 / quickview
  - [x] History lists (commands / folders / files)
  - [x] Transfer panel log + file list (+ jobs sidebar)
  - [x] Plugin menu (select) / About / Update notes
  - [x] Git panel (status / log / branches / stash)
- [x] Mouse drag/jump vía `ScrollBarInteraction` + hit targets por frame (`EnableMouseCapture`, `TrackClickBehavior::JumpToClick`)
- [x] Tema: colores de thumb/track desde `Theme` (`ScrollbarSurface::Panel` / `Popup`)

### 6.4 Estabilidad TUI y anti-glitch (F.3) — lecciones de Grok Build

Problema reportado: UI “funciona pero no termina de quedar bien”; **glitches aleatorios en Windows y Linux**.

#### Causas probables en Pairee hoy

| Síntoma | Causa probable en código actual |
|---------|----------------------------------|
| Parpadeo / frames a medias | `draw` **cada tick ~50 ms** aunque no haya cambios (`app/app/mod.rs`) |
| Destellos al refrescar | `terminal.clear()` completo bajo `terminal_needs_clear` |
| Layout “roto” con Unicode | Cálculo de anchos sin `unicode-width` / segmentación |
| Resize glitchy | Falta de protocolo **synchronized update** (DEC 2026) alrededor del frame |
| Input raro en algunos emuladores | Keyboard enhancement flags + focus change sin degradación unificada |

#### Patrones de Grok Build a **traer** (adaptados, no copiar monorepo)

| Patrón en Grok Build | Aplicación en Pairee | Prioridad |
|----------------------|----------------------|-----------|
| `BeginSynchronizedUpdate` / `EndSynchronizedUpdate` (`crossterm`) alrededor del draw | Envolver `terminal.draw` en sync update → menos tearing | **P0 anti-glitch** |
| Draw **dirty / on-demand** (no pintar si no hay cambio) | Flag `ui_dirty` + redibujar solo tras input/events/background | **P0** |
| `tui-scrollbar` + métricas de thumb fraccional | Ver F.2 | P1 |
| `unicode-width` + `unicode-segmentation` | Truncate/pad de nombres de archivo, columnas de panel | P1 |
| Registro central de acciones (`ActionDef`: id, label, keys, category, when) | Unificar F-keys + palette + help de atajos | **P1 — hecho** (catálogo + paleta; F-keys/help siguen en i18n) |
| `bracketed-paste` en crossterm | CLI / rename / apply-command sin basura de paste | **P1 — hecho** |
| `ansi-to-tui` | Panel de terminal / salida de apply-command con ANSI | **P2 — hecho** (Terminal + apply-command stdout/stderr) |
| `shlex` | Parse seguro de comandos usuario (apply / user menu) | **P2 — hecho** (associations + CLI first token; apply sigue en shell con `%f` quoted) |
| Terminal capability detection (brand, KKP unreliable) | Degradar features en conhost / tmux viejo | P2 |
| Tests PTY e2e de render | Smoke resize + draw en CI (`TestBackend`; TUI-en-PTY aún no) | **P2 — smoke CI** |
| PTY para `command &` / apply | Pipes (`stdout` capturado) | **Hecho** (capa PTY propia `src/terminal/pty`; desde 0.13.0 la pantalla se emula con `vt100`) |
| `xai-ratatui-inline` (viewport inline + scrollback nativo) | **No** copiar de entrada: es chat/REPL, no dual-panel fullscreen | Fuera de alcance |
| Mermaid / markdown heavy stack | Solo si un día el help necesita más; hoy `pulldown-cmark` basta | Fuera / P3 |

#### Checklist anti-glitch

- [x] Envolver frame draw en synchronized update (`Begin/EndSynchronizedUpdate`)
- [x] Introducir `ui_dirty` / skip draw cuando no hace falta pintar
- [x] Rate-limit redraw de progreso de transfer (~12 Hz)
- [x] Evitar `clear()` full-screen salvo resize o cambio de screen mode (admin TTY / exec nativo)
- [x] `unicode-width` + `unicode-segmentation` en listados de paneles (brief/wide/medium/detailed) e history truncate
- [x] Revisar `KeyboardEnhancementFlags` / focus: feature-detect (`supports_keyboard_enhancement` en Unix; CSI push en Windows; restore solo si se empujó)
- [x] `EnableBracketedPaste`: paste llega como un evento, no como teclas sueltas (CLI / rename / apply / prompts de texto)
- [x] Smoke de draw/resize en CI con `ratatui::backend::TestBackend` (no es un PTY real)
- [ ] Checklist **manual** Windows Terminal + conhost + Linux — **pendiente de pase humano**
  - Las sesiones de implementación **no pudieron verificar el TUI a ojo** (resize, destellos, teclado en WT vs conhost vs Linux). El smoke de `TestBackend` no sustituye emuladores reales.
  - [ ] Windows Terminal: arranque, resize, sin destello al refrescar, teclas (kitty/KKP si aplica), paste en CLI y rename
  - [ ] conhost / `cmd.exe`: arranque sin espera larga, teclas legacy, resize sin layout roto
  - [ ] Linux (kitty / gnome-terminal / xterm): resize + paste CLI/rename + focus in/out

### 6.5 Otras librerías de Grok Build candidatas (evaluación)

| Crate / idea | ¿Traer a Pairee? | Notas |
|--------------|------------------|-------|
| `tui-scrollbar` | **Sí** | F.2 |
| `unicode-width` / `unicode-segmentation` | **Sí** | layout estable |
| `keybinds` | **Sí** | F.1 |
| `ratatui-which-key` | **No** | Overlay propio sobre `keybinds` (ver 6.1); no dual-keymap |
| `ansi-to-tui` | **Sí** | pantalla Terminal (`command &`); SGR en viewport |
| `nucleo` (fuzzy) | **Sí** (`nucleo-matcher`) | command palette |
| `sevenz-rust2` | **Sí** | sustituye `sevenz-rust` 0.6 (RUSTSEC-2026-0245) |
| `tracing` (+ subscriber) | **Sí** | sustituyó a `simplelog` |
| `arboard` | **Sí** | Copy path + comando de update al clipboard del SO |
| `signal-hook` | **Sí** (Unix) | señales del proceso |
| `xai-ratatui-textarea` | No (interno monorepo) | Evaluar `tui-textarea` público si hace falta editor embebido |
| `alacritty_terminal` | **No** | Pairee usa su capa PTY propia y, desde 0.13.0, `vt100` para emular la pantalla de los comandos |
| `portable-pty` | **Reemplazado** | Capa PTY propia (`src/terminal/pty`: ConPTY / `posix_openpt`); 0.8 arrastraba `serial` (RUSTSEC-2017-0008) y duplicados |

### 6.6 Orden de implementación sugerido (F)

1. **F.3a** Synchronized update + dirty draw (ROI glitches, bajo riesgo de producto)
2. **F.1** Migración `keybinds` + presets TOML + borrar resolver casero
3. **F.2** `tui-scrollbar` en viewers/help/history/transfer
4. **F.3b** unicode-width + paste + rate-limit progress redraw — **hecho** (paste = bracketed paste)
5. Overlay which-key **sobre el keymap de `keybinds`** (lista filtrable + HUD de prefijo; **no** `ratatui-which-key` / dual-keymap) — **hecho**

---

## 7. Fase C — Estado y modularidad (P1)

**Patrones:** State objects, Dialog stack, Facade de servicios, Event bus.  
**Nota:** tras Fase F, `keybindings/preset.rs` se reduce o desaparece; priorizar monólitos UI restantes.

- [x] Extraer de `AppState`: `HistoryState`, `UpdateState`, `PanelPair`, `PluginHostState`
- [x] `PopupType` en `state/popup/` + `DialogStack` (`replace`/`push`/`pop`; overlay en `state.dialogs`)
- [x] Partir archivos >500 LOC de la lista baseline (`types`, `updater`, `list`, `settings`)
- [x] Receivers de fondo: `try_recv` sobre `&mut` (sin take/put-back). `select!` de event-loop queda fuera (loop síncrono + poll)
- [x] `src/lib.rs` + binario fino (`pairee::run`; `src/main.rs` es `#[tokio::main]`) para tests/benches

### Archivos monolíticos a partir (baseline)

| Archivo | ~LOC | Estado |
|---------|------|--------|
| `src/fs/transfer/worker.rs` | ~1037 | [x] → `worker/` multi-módulo |
| `src/app/input_popup/plugin_menu/dev/options.rs` | ~793 | [x] → `options.rs` + `actions.rs` |
| `src/app/actions/ui_settings.rs` | ~766 | [x] → `ui_settings/{mod,help,plugins,git}.rs` |
| `src/ui/popup/history_lists.rs` | ~742 | [x] → `history_lists/` (lists/search/tree/compare/task/assoc) |
| `src/ui/transfer/panel.rs` | ~676 | [x] → `panel/{mod,jobs,inspector,file_list}.rs` |
| `src/keybindings/preset.rs` | ~602 | [x] → **absorber en Fase F.1 (`keybinds`)** |
| `src/app/state/types.rs` | ~598 | [x] PopupType → `state/popup/`; types.rs ~180 LOC |
| `src/plugin/updater.rs` | ~552 | [x] → `updater/{mod,types,lockfile,registry,ops}.rs` |
| `src/fs/list.rs` | ~521 | [x] → `list/{mod,admin,sort}.rs` |
| `src/config/settings.rs` | ~518 | [x] → `settings/{mod,confirmations,defaults}.rs` |
| `src/ui/viewer.rs` | ~510 | [x] → `viewer/{mod,state,text,hex,image}.rs` |
| `src/app/state/popup/mod.rs` | ~506 | [x] → `paste.rs` + `plugin_widget.rs` |

---

## 8. Fase D — Plugins productivos (P2)

Basado en `docs/technical/plugin-roadmap.md` (G1–G14).

- [x] Diálogos reales end-to-end (confirm/input/select) — `766f2fe`
- [x] Userdata tipados (`File`: name/path/size/is_dir + mime/mtime/is_hidden/is_exec en 1.1.0)
- [x] API async FS + `Command` builder con streaming — `20ccb90`
- [x] Contexto vivo `cx` (snapshot en `pairee.sync` → `pairee.cx` + `File`)
- [x] Plugins de aceptación en CI — `tests/plugin_acceptance/` + `cargo test`
- [x] API docs versionadas (semver de superficie Lua) — `docs/api/lua` v1.1.0
- [x] Actualizar README + help de plugins

---

## 9. Fase E — Producto y distribución (P3)

- [x] Command palette sobre `Action` (`Ctrl+Shift+P`, filtro + Enter)
- [x] Onboarding / primer arranque (elegir preset de teclas) — (este)
- [x] Más idiomas (pipeline localize-helper) — paridad EN/ES + `docs/i18n.md` + CI
- [x] Feature flags (`ssh`, `git`, `plugins`, `image-preview`) — `b7bc71f`
- [x] CI macOS si se declara soporte oficial — `macos-latest` en Check
- [x] Threat model corto (plugins, SSH, update, elevated helper) — `docs/THREAT_MODEL.md`
- [x] Fuzzing parsers (config TOML, manifests, descript.ion, globs) — `src/test_fuzz.rs`

---

## 10. Métricas objetivo (3 meses)

| Métrica | Baseline | Objetivo | Actual |
|---------|----------|----------|--------|
| CI en rama default | No | Sí | **Sí (`master`/`main`)** |
| Platforms en CI | Linux (mal cableado) | Linux + Windows | **Linux + Windows + macOS** |
| Clippy crate allow all | Sí | No | **No** |
| Tests | 115 unit | 115+ y ≥15 integration | **2385 unit + 37 integration** (+ 23 de xtask) |
| Archivos >800 LOC | ≥2 | 0 | **0** (el mayor, `src/fs/privileges.rs`, tiene 774; 18 archivos de `src`, pruebas incluidas, superan 500) |
| Docs con status real | Desfasadas | Índice OK | **Índice + banners** |
| Transfer dual path | Sí | Engine unificado | **Hecho (Fase B)** |
| Command palette | No | Sí | **Sí** |
| Which-key overlay | No | Sobre el keymap actual | **Sí** (`Ctrl+Shift+K` + HUD de prefijo) |
| Keymap stack | Casero crossterm strings | `keybinds` validado | **Hecho F.1** |
| Scrollbars | Ratatui default / ninguno | `tui-scrollbar` en listas largas | **Hecho F.2** (+ mouse drag/jump) |
| Glitches TUI Win/Linux | Presentes | Sync update + dirty draw | **Código F.3 hecho**; checklist manual WT/conhost/Linux **pendiente** |

---

## 11. Registro de commits de este plan

| Fecha | Commit | Qué se hizo |
|-------|--------|-------------|
| 2026-08-12 | `a8bc062` … `9b9c5a0` | Fases A–B: higiene, CI, clippy, transfer engine, purge legacy |
| 2026-08-12 | `007eca7` | docs: plan Fase F |
| 2026-08-12 | _(prev)_ | feat: `keybinds` + validación + dirty/sync draw |
| 2026-08-12 | _(prev)_ | feat: `tui-scrollbar` helper + integración UI (F.2) |
| 2026-08-12 | _(prev)_ | feat: scrollbar mouse drag/jump, clippy collapsible_if, unicode-width (F.2+F.3b) |
| 2026-08-12 | _(prev)_ | refactor: Fase C.1 History/Update/PanelPair + partir monólitos UI |
| 2026-08-12 | _(prev)_ | refactor: C.2 PopupType module + split updater/list/settings |
| 2026-08-12 | _(prev)_ | refactor: C.3 DialogStack + PluginHostState + receiver poll |
| 2026-08-18 | `766f2fe` | feat: Fase D — diálogos plugin reales + File userdata + `pairee.cx` |
| 2026-08-18 | `20ccb90` | feat: Fase D — `pairee.fs` extra + `Command`/`Child` streaming |
| 2026-08-18 | `9891b92` | feat: Fase D — aceptación CI + Lua API v1.0 + README/help |
| 2026-08-18 | `00cddbd` | feat: Fase E — onboarding keymap + threat model |
| 2026-08-18 | `b7bc71f` | feat: Fase E — feature flags SSH/plugins/image |
| 2026-08-18 | `f127215` | feat: Fase E — macOS CI, i18n parity, parser fuzz |
| 2026-08-25 | `a2b21fa` | feat: `src/lib.rs` + anti-glitch clear/KKP |
| 2026-08-25 | `6b8bb13` | feat: checklist TTY anotada, bracketed paste, TestBackend smoke |
| 2026-08-25 | `a07644d` | feat: Settings muestra errores de keymap; docs Gray+ → Plus |
| 2026-08-25 | `3aef747` | refactor: partir `src/ui/viewer.rs` |
| 2026-08-25 | `db0bac2` | refactor: partir `popup/mod.rs` (paste + PluginWidget) |
| 2026-08-25 | `c8d6e8f` | feat: Lua File mime/mtime/hidden/exec (API 1.1.0) |
| 2026-08-25 | `5d1ed7c` | feat: shlex / quoted command-line split |
| 2026-09-06 | `76df38f` | feat: ANSI SGR en pantalla Terminal (`ansi-to-tui`) |
| 2026-09-06 | `2921f53` | test: 15 integration (keymaps, settings TOML, zip extract, i18n) |
| 2026-09-06 | `f5af573` | feat: `arboard` + Copy path (`Ctrl+Shift+C`) |
| 2026-09-07 | `aaae1e4` | ci: `cargo deny` (licenses, advisories, sources) |
| 2026-09-07 | `046fed9` | feat: sevenz-rust2 + nucleo-matcher palette |
| 2026-09-07 | `5a15a63` | feat: ActionDef catalogue for command palette |
| 2026-09-07 | `041b186` | feat: apply-command stdout on Terminal (ANSI) |
| 2026-09-08 | `1cbce79` | feat: overlay which-key sobre el keymap de `keybinds` |
| 2026-09-08 | _(este)_ | feat: PTY real para `command &` y apply-command |

Ver también `git log --oneline master` para el detalle.

---

## 12. Roadmap visual

```text
Alto impacto │  [x CI] [x Clippy] [x Transfer unificado]
             │  [x keybinds + anti-glitch] [x tui-scrollbar]
             │  [x unicode-width paneles] [x AppState groups] [x DialogStack]
             │  [x Docs sync] [x Onboarding] [x Feature flags] [x Plugins D]
             │  [x src/lib.rs] [x anti-glitch clear/KKP] [x bracketed paste]
             │  [x TestBackend draw/resize] [x keymap errors UI] [x Gray+ docs]
             │  [x viewer.rs split] [x popup paste/widget split]
             │  [x File mime/mtime] [x shlex cmdline] [x ansi-to-tui Terminal]
             │  [x ≥15 integration tests] [x arboard Copy path] [x cargo deny]
             │  [x sevenz-rust2] [x nucleo palette] [x ActionDef catalogue]
             │  [x apply-command Terminal stdout]
             │  [x which-key overlay sobre keybinds]
             │  [x PTY real command & / apply-command]
Bajo impacto │  [x Más idiomas pipeline ] [x macOS CI ]
             │  [ checklist TTY manual WT/conhost/Linux ]
             └────────────────────────────────────────────
               Bajo esfuerzo              Alto esfuerzo
```

---

## 13. Conclusión operativa

**Fase A, B, C, D, E y F (principal) cerradas.**  
**Fase C:** grupos de estado + `DialogStack` + `src/lib.rs`.  
**Fase D cerrada** (diálogos, File/cx, fs+Command, aceptación CI, API Lua v1).  
**Fase E cerrada** (onboarding, flags, threat model, i18n pipeline, fuzz parsers, CI macOS).  
**Fase F:** keybinds, scrollbars, unicode-width, dirty draw, sync-update, less `clear()`, keyboard feature-detect, bracketed paste, TestBackend smoke, overlay which-key sobre el keymap actual, PTY real para Terminal/apply-command.  
**Fase G (G.1–G.5):** backlog funcional cerrado salvo el pase manual en terminales reales; `clippy::too_many_lines` (100) activo sin excepciones y duplicación en 0.73 %.  
Siguiente: **checklist TTY manual** (pase humano WT/conhost/Linux/macOS), lo único abierto de este plan.  
`ratatui-which-key` no se usa (no dual-keymap). `alacritty_terminal` no se usa: los comandos se muestran con `vt100`.

---

*Última actualización del progreso: 2026-12-11 (indicadores de la 0.15.0; queda solo el pase manual en terminales).*

---

## 14. Fase G — Backlog funcional y cierre de pendientes (iniciada 2026-10-08)

Base: `master` `fb0db86` (seguridad, async, deduplicación y editor interno ya integrados; CI verde en Linux/macOS/Windows).

Reglas de cada tarea: worktree propio, commits incrementales, `docs/UNRELEASED.md` + ayuda EN/ES actualizados en el mismo commit, cero duplicación, archivos < 500 LOC, `fmt` + `clippy -D warnings` + `test` + paridad i18n en verde antes de integrar. Integración en `master` al final de cada oleada, con CI verde.

### G.1 Oleada 1 — funciones aisladas (en paralelo)

- [x] Renombrado múltiple con patrones (`[N]`, `[E]`, `[C]`, fechas, regex) y vista previa
- [x] Tamaño de carpetas (Space/F3 sobre carpeta) y vista de uso de disco tipo ncdu, cancelable
- [x] Sincronizar carpetas: comparación recursiva (tamaño/fecha/hash), plan de acciones y aplicación vía Transfer Engine
- [x] Visor y Quick View: detección de codificación (`chardetng` + `encoding_rs`) y lectura progresiva por bloques
- [x] Editor: selección por bloques, copiar/cortar/pegar (portapapeles del sistema), Shift+F2 en la barra de teclas F
- [x] Panel Git: apertura y refresco (status + log) en segundo plano
- [x] Registro de plugins: declarar `[permissions] commands` en los plugins oficiales que ejecutan comandos; plantilla actualizada

### G.2 Oleada 2 — capa de origen de paneles

- [x] Trait de origen/VFS para paneles (local, SSH, archivo); navegar dentro de zip/tar/7z como carpetas, copiar desde y hacia ellos (`fs::vfs::Vfs` + `PanelSource`; escritura solo en zip)
- [x] Deshacer (renombrar, mover, enviar a papelera) con diario de operaciones

### G.3 Oleada 3 — pestañas

- [x] Pestañas por panel (crear, cerrar, cambiar, duplicar, mover, bloquear, renombrar; barra con clic; resultados en segundo plano enrutados por `TabId`)

### G.4 Oleada 4 — sesión y observación

- [x] Restaurar sesión (rutas, pestañas, vista, orden) y `--cwd-file` para `cd` al salir
- [x] Refresco automático con `notify` + debounce, sondeo en unidades de red (`fs::watch`: estrategias Watch/Poll, `Coalescer`; `app::auto_refresh`)

### G.5 Oleada 5 — cierre

- [x] Funciones de más de 100 líneas: dividir despachos en tablas/handlers; activar `clippy::too_many_lines` (umbral 100 en `clippy.toml`, lint en `[lints.clippy]` de `Cargo.toml`; 38 funciones divididas sin ningún `#[allow]`; duplicación 0.73 %, ver `docs/technical/duplication-report.md`)
- [x] Pruebas de humo de la TUI completas (TestBackend) cubriendo editor, Hotlist, accesos a carpetas, papelera, copiar/mover, progreso Git y las funciones nuevas (`src/test_harness/` + `src/smoke_tests/`, keymaps norton y vscode; encontraron y corrigieron la copia de un solo elemento desde/hacia archivos comprimidos y cambios perdidos al armar el refresco automático)
  - Pasada manual que sigue haciendo falta (no automatizable con TestBackend): aspecto real en terminales (colores, anchos de emoji/CJK por emulador, parpadeo, sincronización DEC 2026), teclas que intercepta el terminal (Alt+flechas, Ctrl+Tab, Ctrl+Enter, AltGr), portapapeles del sistema, ratón real (arrastrar, rueda), enlaces simbólicos en Windows, papelera de macOS, SSH/SFTP contra un servidor real, unidades de red (sondeo), editor/visor externos y terminal en segundo plano (PTY), elevación de privilegios, actualizaciones y plugins instalados
- [x] Pulido de lo pendiente de G.1–G.2:
  - [x] atajos por defecto para "calcular tamaños" (`Alt+S`) y "uso de disco" (`Alt+D`) en los tres keymaps; la vista de uso de disco quita lo borrado al terminar el trabajo (también SFTP); los tamaños de carpetas se vuelven a medir al releer si cambió la fecha de la carpeta
  - [x] copiar dentro de un zip respeta la resolución de conflictos (resolver compartido con la copia local); soporte tar.bz2/tar.xz (decodificadores Rust puros); archivos anidados de solo lectura (copia temporal, tope 512 MiB); operaciones en archivos comprimidos en el diario como no reversibles
  - [x] recuperar en paneles SSH lo que la capa VFS dejó como "no disponible": F7 renombrar (deshacible), F6 mover en el mismo servidor (deshacible), F4 editar (copia local subida al guardar con comprobación de cambios), atributos (`chmod` vía `setstat`, propietario numérico y fecha); F8/crear carpeta/F3 verificados
  - [x] refresco automático opcional de paneles SFTP por sondeo (`auto_refresh_ssh`, intervalo `auto_refresh_ssh_poll_secs`); `disable_panel_update_object_count` se aplica literalmente (las carpetas que lo superan no se refrescan solas)
  - [x] operaciones locales del panel Git (stage, unstage, descartar, diff, commit, stash, ramas, etiquetas) en segundo plano (`app::git_local`)
  - [x] presets de teclas sin errores ni combinaciones duplicadas (`Ctrl+Shift+<letra>` como `Ctrl+<MAYÚSCULA>`, F2/Ctrl+F duplicados en VSCode) con prueba de carga de los tres presets
  - [x] etiqueta Shift+F6 en la barra de teclas F (filas Shift/Ctrl/Alt derivadas del mapa de teclas con una tabla acción → etiqueta)
  - [x] scroll con ratón en la vista previa del renombrado múltiple (`ScrollTargetId::MultiRenamePreview`; la rueda desplaza la vista bajo el puntero)
  - [x] selección por bloques con teclado en Windows Terminal (Alt+Shift+flechas lo intercepta la terminal): modo bloque `Ctrl+B` (Shift+flechas selecciona bloque) y `Ctrl+Alt+Shift`+flechas
- [x] Mover `docs/UNRELEASED.md` a la siguiente versión en `docs/CHANGELOG.md` cuando se publique (lo hace `cargo xtask release` en cada versión; última: 0.15.0)

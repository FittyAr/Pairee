# Pairee Plugin Lua API Reference

This document describes the Lua API surface exposed to Pairee plugins. The versioned contract is **Lua API v1.3.0** (`pairee._lua_api_version`) — see [`docs/api/lua/v1.md`](../../docs/api/lua/v1.md). For architecture see [`docs/technical/plugin-system-design.md`](../../docs/technical/plugin-system-design.md) and the [plugin roadmap](../../docs/technical/plugin-roadmap.md). How-to: [`docs/plugin-dev-guide.md`](../../docs/plugin-dev-guide.md).

---

## 1. Global namespace `pairee`

Inside a plugin's `main.lua`, the table `pairee` is the only public entry point. Every function in this document is reachable as `pairee.<name>` (or, for the legacy `app.*` family, `pairee.app.<name>`).

| Entry | Purpose | Status |
|---|---|---|
| `pairee.app` | Legacy application surface (cwd, cd, focus, set_focus, notify, confirm, input, hovered) | Stable; `confirm`/`input` emit a deprecation warning — use the top-level forms |
| `pairee.emit(action, args)` | Dispatch any registered action by name | New in M0 |
| `pairee.confirm({pos, title, body})` | Open a real confirm dialog (Y/N) | Implemented (TUI) |
| `pairee.input({pos, title, value, obscure, realtime, debounce})` | Open a real input dialog | Implemented (TUI; realtime streaming later) |
| `pairee.which({cands, silent})` | Prompt the user to press one of several candidate keys | Implemented (TUI) |
| `pairee.cx` | Live panel context (`active.cwd` / `url`, `hovered` File, `selected`; `tabs`, `tasks`, `yanked`) | Filled inside `pairee.sync`; `tabs` / `tasks` / `yanked` / `url` new in 1.3 |
| `pairee.notify({title, content, level, timeout})` | Show a structured notification | New in M0 |
| `pairee.file_cache(file, skip)` | Get a stable cache path for a `(file, skip)` pair | New in M0 |
| `pairee.utils.target_os()` | Return `"linux"` / `"macos"` / `"windows"` / ... | New in M0 |
| `pairee.utils.target_family()` | Return `"unix"` / `"windows"` / `"wasm"` | New in M0 |
| `pairee.utils.time()` | Return the current UNIX epoch in seconds (float) | New in M0 |
| `pairee.utils.hash(str)` | Return a stable 64-bit hash of `str` as a hex string | New in M0 |
| `pairee.fs.*` | Filesystem (`read`, `write`, `exists`, `stat`/`file`, `list`/`read_dir`, `mkdir`, `remove`, `rename`, `copy`, `spawn`) | Stable + mkdir/remove/rename/copy; 1.3: remote URLs (`sftp://`, `ftp://`, `webdav://`, `s3://`, ...) of connections open in a panel, for trusted plugins (read-only in Secure Mode) |
| `pairee.Command` | Process builder (`:arg` `:cwd` `:env` `:stdin/out/err` `:spawn` `:output`) | Implemented; Child streams via pipes |
| `pairee.ui.*` | Widgets: `Style`, `Span`, `Line`, `Text`, `Paragraph`, `List`, `Table` / `Row`, `Gauge`, `Border`, `Layout`, `Constraint` (chained builders) | Stable (1.2: userdata) |
| `pairee.ui.Rect / Pad / Pos / Bar / Clear / Fill`, `widget:area(rect)`, `Layout:split(rect)` | Place widgets at positions of the preview (`job.area` is a `Rect`); `peek` may return a list of widgets | New in 1.3 |
| `pairee.Path / Url / Cha / Error` | Typed path, URL, file-information and error values; `pairee.fs.cha(path)`; a `File` has every `Cha` field (1.3) | New in 1.2 |
| `pairee.clipboard(text?)` | Write the clipboard (several lines: Pairee tells the user which plugin copied them); read it (trusted plugins outside Secure Mode only) | New in 1.2 |
| `pairee.state.get / set / all / clear` | Small store kept between calls and sessions | New in 1.2 |
| `pairee.image.show / info / precache` | Images in previews | New in 1.2 |
| `pairee.preview_code / preview_widget` | Highlighted text preview with line numbers; show a widget later | New in 1.2 |
| `pairee.rt` / `pairee.th` | Runtime facts and preferences; theme colors as styles | New in 1.2 |
| `pairee.utils.user_name / host_name / uid / gid / group_name` | Who and where Pairee runs (`nil` where the platform has none) | New in 1.2 |
| `pairee.ps.sub / pub / unsub` | Local pub/sub; callbacks get `(data, meta)` with the sender set by Pairee (`meta.sender`, `meta.trusted`, `meta.from_host`); untrusted plugins cannot publish `on_*` / `pairee.*` names | Stable |
| `pairee.log.*` | Log a message at the given level | Stable |
| `pairee.sync(fn)` | Snapshot-bridge into the main thread state (also `--- @sync <method>`) | Stable |
| `pairee.settings.*` | Read access to the plugin's resolved settings | Stable |
| `pairee.t(key, vars)` | Localised string lookup with variable interpolation | Stable |
| `pairee._secure_mode` | Boolean: `true` when global Secure Mode is active | Stable |
| `pairee._lua_api_version` | Semver string of this Lua surface (`1.3.0`) | Stable |

---

## 2. `pairee.emit(action, args)` — action dispatch

`pairee.emit` is the single, unified entry point for triggering any action that is registered in the application's key-binding resolver.

```lua
pairee.emit("cd", "/tmp")                        -- string arg
pairee.emit("cd", { path = "/tmp" })             -- table arg
pairee.emit("set_focus", "left")                 -- alias: "focus" also works
pairee.emit("select_item")                       -- any keymap action id, without args
```

`args` is converted to a JSON value (Lua table → JSON object, integer-indexed Lua table → JSON array, scalar → JSON scalar) and forwarded to the main thread. The dispatcher runs the action synchronously on the main thread.

| Status | Action name | Args | Effect |
|---|---|---|---|
| M0 | `"cd"` | `string` or `{path = string}` | Navigate the active panel to the given path |
| M0 | `"set_focus"` / `"focus"` | `string` or `{side = string}` | Switch focus to `"left"` or `"right"` |
| Stable | any keymap action id (`copy`, `go_to_tab_2`, `plugin.<name>.<command>`) | none | Runs it like a key press; untrusted plugins may fire only non-destructive actions (see §9) |

The dispatcher is fire-and-forget; `pairee.emit` does not return a result.

---

## 3. `pairee.confirm({pos, title, body})` and `pairee.input({pos, title, value, obscure, realtime, debounce})`

These are the new structured dialog APIs. They replace the legacy `pairee.app.confirm(title, msg)` and `pairee.app.input(title, default)` stubs.

```lua
-- Confirm: returns true if the user accepts, false if they cancel.
local ok = pairee.confirm({
    pos   = { "center", w = 50, h = 10 },
    title = "Overwrite file?",
    body  = "The destination file already exists.",
})
if not ok then return end

-- Input: returns a table { value, event }; event is 1 on Enter and 2 on Esc.
local result = pairee.input({
    pos      = { "top-center", w = 60, h = 3 },
    title    = "New folder name",
    value    = "",
    obscure  = false,
    realtime = false,
    debounce = 0.3,
})
if result and result.event == 1 then
    print("user typed:", result.value, "event:", result.event)
end
```

`event` is an integer tag:

| Value | Meaning |
|---|---|
| 0 | unknown / channel closed (default) |
| 1 | submitted (Enter) |
| 2 | cancelled (Esc) |
| 3 | typed (realtime only) |

The user sees a real overlay. Confirm returns after **Y/Enter** (true) or **N/Esc** (false). Input returns `{ value, event }` after **Enter** (`event = 1`) or **Esc** (`event = 2`, empty value). Password-style input uses `obscure = true`. Realtime streaming (`event = 3`) is reserved; the dialog still accepts `realtime`/`debounce` but only replies once.

### 3.1 Legacy `pairee.app.confirm(title, msg)` and `pairee.app.input(title, default)`

These still work (they open the same TUI) but log a deprecation warning. Migrate to the structured forms above.

---

## 4. `pairee.which({cands, silent})` — key-prompt

Prompts the user to press one of the candidate keys, returns the 1-based index of the selected candidate (or `nil` if the user cancels).

```lua
local idx = pairee.which({
    silent = false,
    cands = {
        { on = "a",                 desc = "press a" },
        { on = "<C-c>",             desc = "cancel" },
        { on = { "j", "<Down>" },   desc = "down" },
    },
})
if idx == 1 then
    -- user pressed a
end
```

`on` may be a single key string or a list of equivalent keys. `desc` is an optional human-readable description shown next to the candidate.

The overlay lists candidates (unless `silent = true`). Esc cancels (`nil`). Matching is case-insensitive and accepts both Lua (`<C-c>`, `<Down>`) and resolver (`Ctrl+c`, `Down`) key spellings.

---

## 5. `pairee.notify({title, content, level, timeout})` — structured notification

```lua
pairee.notify({
    title   = "Hello",
    content = "World",
    level   = "warn",        -- "info" | "success" | "warn" | "error", default "info"
    timeout = 2.5,          -- seconds an "info" message stays (then it goes away)
})
```

It shows `title: content` in Pairee's own message box for the level: `"error"` in the error box (*Error*, red), `"warn"` in the warning box (*Warning*, yellow border), and anything else in the information box. `"warning"` and `"err"` are accepted too. An `"info"` notification with a `timeout`, and any `"success"` one, is a short message in the bottom-right corner instead: it takes no keys and goes away by itself (after `timeout` seconds, or four).

The legacy `pairee.app.notify(title, msg, level)` still works and honours `level` the same way (it may be left out: `"info"`). New plugins should use the structured form.

---

## 6. `pairee.file_cache(file, skip)` — stable cache path

Returns an absolute path under `<Pairee cache>/preview_cache/` that is unique to the `(file, skip)` pair. Use this to cache expensive previewer output (image conversions, OCR results, etc.) across invocations.

```lua
local cache = pairee.file_cache(job.file.url, job.skip)
if cache then
    local f = io.open(cache, "r")
    if f then f:close() else -- generate the cache file end
end
```

The cache directory is created lazily on the first call. `pairee.file_cache` returns `nil` if the cache directory cannot be created.

---

## 7. `pairee.utils.*` — basic utilities

```lua
local os   = pairee.utils.target_os()      -- "linux" | "macos" | "windows" | ...
local fam  = pairee.utils.target_family()  -- "unix"  | "windows" | "wasm"
local now  = pairee.utils.time()           -- float seconds since UNIX epoch
local hash = pairee.utils.hash("payload")  -- 16-char hex string
```

`hash` is non-cryptographic (uses the standard library's `DefaultHasher`, which is SipHash-based). It is stable across runs of the same Pairee binary but is not portable across architectures or even library versions — do not use it for security-sensitive comparisons.

---

## 8. `pairee.Command` — process builder

Trusted plugins can spawn processes with streaming stdio. Untrusted plugins are rejected; Secure Mode still applies the command blacklist.

```lua
local out = pairee.Command("rg"):arg("-n"):arg("TODO"):output()
print(out.stdout, out.status.code)

local child = pairee.Command("cat")
    :stdin(pairee.Command.PIPED)
    :stdout(pairee.Command.PIPED)
    :spawn()
child:write_all("hello\n")
child:close_stdin()
local streamed = child:wait_with_output()
```

`Command.NULL` / `PIPED` / `INHERIT` select stdio. Child methods: `id`, `write_all`, `read`, `read_line`, `close_stdin`, `wait`, `wait_with_output`, `try_wait`, `start_kill`.

---

## 9. Sandbox and secure mode

Plugins run in a Lua sandbox that:

- Exposes only `base`, `table`, `string`, `utf8`, and `math` (in untrusted mode).
- Removes `load`, `loadstring`, `dofile`, and `loadfile` (in untrusted mode).
- Replaces `require` with a loader limited to the plugin's own directory (works in untrusted mode too; modules are cached per plugin).
- Blocks `pairee.fs.spawn` and any `io`/`os`/`package` access (in untrusted mode).
- Lets untrusted plugins fire only non-destructive actions with `pairee.emit` (navigation, view, sort, selection, help, their own commands).
- Aborts any call into the plugin that runs for more than 10 seconds (time inside C functions included).

When Secure Mode is active (`secure_mode = true`, toggled with `s` in the Plugin Manager):

- Commands must be declared in the manifest and are never shells, interpreters, editors or network tools; `Command:env` only sets locale/terminal/colour variables and `Command:cwd` must stay inside the jail.
- Arguments that make a declared tool run another program are refused: `git -c core.sshCommand=…` (and other config keys that name programs, `alias.*`), `--upload-pack`, `--exec`, `ext::` URLs; `tar --to-command` / `--use-compress-program` / `-I`; `fd --exec`; `rg --pre`; `zip -TT`; `fzf --preview` and `--bind` actions that run commands; `less +…`.
- File reads are restricted to the active workspace + the user's config and cache directories + the plugin's folders; writes to the workspace, the cache and the plugin's data folder (Pairee's config folder is read-only).

See section 13, *Sandboxing, Trusted Mode, and Secure Mode Protection*, in `docs/plugin-dev-guide.md` for the full matrix.

---

## 10. Cross-platform notes

- `pairee.utils.target_os()` returns the compile-time OS string from `std::env::consts::OS`. Use it to gate OS-specific code paths.
- `pairee.utils.target_family()` returns `"unix"`, `"windows"`, or `"wasm"`. Prefer it over `target_os` for portability checks.
- File paths in Pairee are always `std::path::Path`; never hardcode `/` or `\`. Plugins receive paths as strings and should use the platform-appropriate separator (Lua's `package.config:sub(1,1)` gives it on the running platform).

---

## 11. Migration cheatsheet

| Old (M0 and earlier) | New (M0+) | Notes |
|---|---|---|
| `pairee.app.cd(path)` | `pairee.emit("cd", path)` or `pairee.emit("cd", { path = path })` | Old form still works |
| `pairee.app.set_focus(side)` | `pairee.emit("set_focus", side)` or `pairee.emit("focus", side)` | Old form still works |
| `pairee.app.confirm(title, msg)` | `pairee.confirm({pos=..., title=title, body=msg})` | Old form logs deprecation; both open the real TUI |
| `pairee.app.input(title, default)` | `pairee.input({pos=..., title=title, value=default, obscure=..., realtime=..., debounce=...})` | Old form logs deprecation; both open the real TUI |
| `pairee.app.notify(title, msg, level)` | `pairee.notify({title=title, content=msg, level=level, timeout=...})` | Old form still works |
| (no equivalent) | `pairee.which({cands=..., silent=...})` | Real key-prompt overlay |
| (no equivalent) | `pairee.cx.active.hovered` / `.selected` / `.cwd` | `File` userdata inside `pairee.sync` |
| `pairee.fs.spawn(cmd, args)` | `pairee.Command(cmd):arg(...):output()` | Streaming Child + PIPED stdio |
| (no equivalent) | `pairee.file_cache(file, skip)` | M0 fully functional |
| (no equivalent) | `pairee.utils.target_os / target_family / time / hash` | M0 fully functional |

For the original gap analysis and what is still open, see [`docs/technical/plugin-roadmap.md`](../../docs/technical/plugin-roadmap.md).

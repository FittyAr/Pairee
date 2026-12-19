# Referencia de la API Lua de Plugins de Pairee

Este documento describe la superficie de la API Lua expuesta a los plugins de Pairee. El contrato versionado es **API Lua v1.3.0** (`pairee._lua_api_version`) — ver [`docs/api/lua/v1.md`](../../docs/api/lua/v1.md). Arquitectura: [`plugin-system-design-es.md`](../../docs/technical/plugin-system-design-es.md). Guía: [`plugin-dev-guide-es.md`](../../docs/plugin-dev-guide-es.md).

---

## 1. Namespace global `pairee`

Dentro del `main.lua` de un plugin, la tabla `pairee` es el único punto de entrada público. Cada función de este documento es accesible como `pairee.<nombre>` (o, para la familia legacy `app.*`, como `pairee.app.<nombre>`).

| Entrada | Propósito | Estado |
|---|---|---|
| `pairee.app` | Superficie de aplicación legacy (cwd, cd, focus, set_focus, notify, confirm, input, hovered) | Estable; `confirm`/`input` emiten un aviso de deprecación — use las formas top-level |
| `pairee.emit(action, args)` | Despacha cualquier acción registrada por nombre | Nuevo en M0 |
| `pairee.confirm({pos, title, body})` | Abre un diálogo de confirmación real (Sí/No) | Implementado (TUI) |
| `pairee.input({pos, title, value, obscure, realtime, debounce})` | Abre un diálogo de entrada real | Implementado (TUI; streaming realtime más adelante) |
| `pairee.which({cands, silent})` | Pide al usuario presionar una de varias teclas candidatas | Implementado (TUI) |
| `pairee.cx` | Contexto vivo del panel (`active.cwd` / `url`, `hovered` File, `selected`; `tabs`, `tasks`, `yanked`) | Se rellena dentro de `pairee.sync`; `tabs` / `tasks` / `yanked` / `url` nuevos en 1.3 |
| `pairee.notify({title, content, level, timeout})` | Muestra una notificación estructurada | Nuevo en M0 |
| `pairee.file_cache(file, skip)` | Obtiene una ruta de caché estable para un par `(archivo, skip)` | Nuevo en M0 |
| `pairee.utils.target_os()` | Devuelve `"linux"` / `"macos"` / `"windows"` / ... | Nuevo en M0 |
| `pairee.utils.target_family()` | Devuelve `"unix"` / `"windows"` / `"wasm"` | Nuevo en M0 |
| `pairee.utils.time()` | Devuelve el epoch UNIX actual en segundos (float) | Nuevo en M0 |
| `pairee.utils.hash(str)` | Devuelve un hash estable de 64 bits de `str` como cadena hex | Nuevo en M0 |
| `pairee.fs.*` | Filesystem (`read`, `write`, `exists`, `stat`/`file`, `list`/`read_dir`, `mkdir`, `remove`, `rename`, `copy`, `spawn`) | Estable + mkdir/remove/rename/copy; 1.3: URLs remotas (`sftp://`, `ftp://`, `webdav://`, `s3://`, ...) de conexiones abiertas en un panel, para plugins confiables (solo lectura en Secure Mode) |
| `pairee.Command` | Builder de procesos (`:arg` `:cwd` `:env` `:stdin/out/err` `:spawn` `:output`) | Implementado; Child con pipes |
| `pairee.ui.*` | Widgets: `Style`, `Span`, `Line`, `Text`, `Paragraph`, `List`, `Table` / `Row`, `Gauge`, `Border`, `Layout`, `Constraint` (constructores encadenables) | Estable (1.2: userdata) |
| `pairee.ui.Rect / Pad / Pos / Bar / Clear / Fill`, `widget:area(rect)`, `Layout:split(rect)` | Ubican widgets en posiciones de la vista previa (`job.area` es un `Rect`); `peek` puede devolver una lista de widgets | Nuevo en 1.3 |
| `pairee.Path / Url / Cha / Error` | Valores tipados de ruta, URL, información de archivo y error; `pairee.fs.cha(ruta)`; un `File` tiene todos los campos de `Cha` (1.3) | Nuevo en 1.2 |
| `pairee.clipboard(texto?)` | Escribir el portapapeles (varias líneas: Pairee avisa qué plugin las copió); leerlo (solo plugins de confianza fuera del Modo Seguro) | Nuevo en 1.2 |
| `pairee.state.get / set / all / clear` | Pequeño almacén que se conserva entre llamadas y sesiones | Nuevo en 1.2 |
| `pairee.image.show / info / precache` | Imágenes en las vistas previas | Nuevo en 1.2 |
| `pairee.preview_code / preview_widget` | Vista previa de texto resaltado con números de línea; mostrar un widget más tarde | Nuevo en 1.2 |
| `pairee.rt` / `pairee.th` | Datos y preferencias del entorno; colores del tema como estilos | Nuevo en 1.2 |
| `pairee.utils.user_name / host_name / uid / gid / group_name` | Quién y dónde ejecuta Pairee (`nil` donde la plataforma no lo tiene) | Nuevo en 1.2 |
| `pairee.ps.sub / pub / unsub` | Pub/sub local; los callbacks reciben `(data, meta)` con el remitente fijado por Pairee (`meta.sender`, `meta.trusted`, `meta.from_host`); los plugins no confiables no pueden publicar nombres `on_*` / `pairee.*` | Estable |
| `pairee.log.*` | Loguea un mensaje en el nivel dado | Estable |
| `pairee.sync(fn)` | Bridge de snapshot al estado del hilo principal (también `--- @sync <método>`) | Estable |
| `pairee.settings.*` | Acceso de lectura a los settings resueltos del plugin | Estable |
| `pairee.t(key, vars)` | Búsqueda de cadenas localizadas con interpolación de variables | Estable |
| `pairee._secure_mode` | Booleano: `true` cuando Secure Mode global está activo | Estable |
| `pairee._lua_api_version` | Semver de esta superficie Lua (`1.3.0`) | Estable |

---

## 2. `pairee.emit(action, args)` — despacho de acciones

`pairee.emit` es el punto de entrada unificado para disparar cualquier acción registrada en el resolver de keybindings de la aplicación.

```lua
pairee.emit("cd", "/tmp")                        -- argumento string
pairee.emit("cd", { path = "/tmp" })             -- argumento tabla
pairee.emit("set_focus", "left")                 -- alias: "focus" también funciona
pairee.emit("select_item")                       -- cualquier id de acción del mapa de teclas, sin argumentos
```

`args` se convierte a un valor JSON (tabla Lua → objeto JSON, tabla Lua con índices enteros → array JSON, escalar → escalar JSON) y se reenvía al hilo principal. El despachador ejecuta la acción sincrónicamente en el hilo principal.

| Estado | Nombre de acción | Args | Efecto |
|---|---|---|---|
| M0 | `"cd"` | `string` o `{path = string}` | Navega el panel activo a la ruta dada |
| M0 | `"set_focus"` / `"focus"` | `string` o `{side = string}` | Cambia el foco a `"left"` o `"right"` |
| Estable | cualquier id de acción del mapa de teclas (`copy`, `go_to_tab_2`, `plugin.<nombre>.<comando>`) | ninguno | La ejecuta como una pulsación de tecla; los plugins untrusted solo pueden disparar acciones no destructivas (ver §9) |

El despachador es fire-and-forget; `pairee.emit` no devuelve resultado.

---

## 3. `pairee.confirm({pos, title, body})` y `pairee.input({pos, title, value, obscure, realtime, debounce})`

Estas son las nuevas APIs estructuradas de diálogo. Reemplazan los stubs legacy `pairee.app.confirm(title, msg)` y `pairee.app.input(title, default)`.

```lua
-- Confirm: devuelve true si el usuario acepta, false si cancela.
local ok = pairee.confirm({
    pos   = { "center", w = 50, h = 10 },
    title = "¿Sobrescribir archivo?",
    body  = "El archivo de destino ya existe.",
})
if not ok then return end

-- Input: devuelve una tabla { value, event }; event es 1 con Enter y 2 con Esc.
local resultado = pairee.input({
    pos      = { "top-center", w = 60, h = 3 },
    title    = "Nuevo nombre de carpeta",
    value    = "",
    obscure  = false,
    realtime = false,
    debounce = 0.3,
})
if resultado and resultado.event == 1 then
    print("usuario escribió:", resultado.value, "event:", resultado.event)
end
```

`event` es una etiqueta entera:

| Valor | Significado |
|---|---|
| 0 | desconocido / canal cerrado (default) |
| 1 | enviado (Enter) |
| 2 | cancelado (Esc) |
| 3 | tecleado (solo realtime) |

El usuario ve un overlay real. Confirm termina con **S/Enter** (true) o **N/Esc** (false). Input devuelve `{ value, event }` con **Enter** (`event = 1`) o **Esc** (`event = 2`, valor vacío). `obscure = true` oculta el texto. El streaming realtime (`event = 3`) queda reservado; el diálogo acepta `realtime`/`debounce` pero solo responde una vez.

### 3.1 Legacy `pairee.app.confirm(title, msg)` y `pairee.app.input(title, default)`

Siguen funcionando (abren el mismo TUI) pero loguean un aviso de deprecación. Migre a las formas estructuradas anteriores.

---

## 4. `pairee.which({cands, silent})` — prompt de teclas

Pide al usuario presionar una de las teclas candidatas, devuelve el índice 1-based del candidato seleccionado (o `nil` si el usuario cancela).

```lua
local idx = pairee.which({
    silent = false,
    cands = {
        { on = "a",                 desc = "presiona a" },
        { on = "<C-c>",             desc = "cancelar" },
        { on = { "j", "<Down>" },   desc = "abajo" },
    },
})
if idx == 1 then
    -- el usuario presionó a
end
```

`on` puede ser una sola cadena de tecla o una lista de teclas equivalentes. `desc` es una descripción legible opcional que se muestra junto al candidato.

El overlay lista los candidatos (salvo `silent = true`). Esc cancela (`nil`). La coincidencia no distingue mayúsculas y acepta tanto el estilo Lua (`<C-c>`, `<Down>`) como el del resolver (`Ctrl+c`, `Down`).

---

## 5. `pairee.notify({title, content, level, timeout})` — notificación estructurada

```lua
pairee.notify({
    title   = "Hola",
    content = "Mundo",
    level   = "warn",        -- "info" | "success" | "warn" | "error", default "info"
    timeout = 2.5,          -- segundos que dura un mensaje "info" (luego se va)
})
```

Muestra `title: content` en el cuadro de mensaje propio de Pairee para el nivel: `"error"` en el cuadro de error (*Error*, en rojo), `"warn"` en el de advertencia (*Advertencia*, borde amarillo) y cualquier otro en el de información. También se aceptan `"warning"` y `"err"`. Una notificación `"info"` con `timeout`, y cualquier `"success"`, es en cambio un mensaje breve en la esquina inferior derecha: no toma teclas y se va sola (a los `timeout` segundos, o a los cuatro).

La forma legacy `pairee.app.notify(title, msg, level)` sigue funcionando y respeta `level` del mismo modo (puede omitirse: `"info"`). Los plugins nuevos deberían usar la forma estructurada.

---

## 6. `pairee.file_cache(file, skip)` — ruta de caché estable

Devuelve una ruta absoluta bajo `<caché de Pairee>/preview_cache/` que es única al par `(archivo, skip)`. Úsela para cachear salida costosa del previewer (conversiones de imagen, resultados de OCR, etc.) entre invocaciones.

```lua
local cache = pairee.file_cache(job.file.url, job.skip)
if cache then
    local f = io.open(cache, "r")
    if f then f:close() else -- genera el archivo de caché end
end
```

El directorio de caché se crea perezosamente en la primera llamada. `pairee.file_cache` devuelve `nil` si el directorio de caché no puede crearse.

---

## 7. `pairee.utils.*` — utilidades básicas

```lua
local so   = pairee.utils.target_os()      -- "linux" | "macos" | "windows" | ...
local fam  = pairee.utils.target_family()  -- "unix"  | "windows" | "wasm"
local now  = pairee.utils.time()           -- float segundos desde el epoch UNIX
local hash = pairee.utils.hash("payload")  -- string hex de 16 caracteres
```

`hash` no es criptográfico (usa el `DefaultHasher` de la librería estándar, basado en SipHash). Es estable entre ejecuciones del mismo binario de Pairee pero no es portable entre arquitecturas ni versiones de librería — no lo use para comparaciones sensibles a la seguridad.

---

## 8. `pairee.Command` — builder de procesos

Los plugins trusted pueden lanzar procesos con stdio en streaming. Los untrusted se rechazan; Secure Mode sigue aplicando la lista negra de comandos.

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

`Command.NULL` / `PIPED` / `INHERIT` eligen el stdio. Métodos de Child: `id`, `write_all`, `read`, `read_line`, `close_stdin`, `wait`, `wait_with_output`, `try_wait`, `start_kill`.

---

## 9. Sandbox y secure mode

Los plugins corren en un sandbox Lua que:

- Expone solo `base`, `table`, `string`, `utf8` y `math` (en modo untrusted).
- Elimina `load`, `loadstring`, `dofile` y `loadfile` (en modo untrusted).
- Reemplaza `require` con un loader limitado al directorio del propio plugin (funciona también en modo untrusted; los módulos se guardan por plugin).
- Bloquea `pairee.fs.spawn` y cualquier acceso a `io`/`os`/`package` (en modo untrusted).
- Permite a los plugins untrusted disparar con `pairee.emit` solo acciones no destructivas (navegación, vista, orden, selección, ayuda, sus propios comandos).
- Aborta toda llamada al plugin que dure más de 10 segundos (incluido el tiempo dentro de funciones C).

Cuando Secure Mode está activo (`secure_mode = true`, se alterna con `s` en el Gestor de plugins):

- Los comandos deben estar declarados en el manifiesto y nunca son shells, intérpretes, editores ni herramientas de red; `Command:env` solo fija variables de idioma/terminal/color y `Command:cwd` debe quedar dentro de la jaula.
- Se rechazan los argumentos que hacen que una herramienta declarada ejecute otro programa: `git -c core.sshCommand=…` (y otras claves de configuración que nombran programas, `alias.*`), `--upload-pack`, `--exec`, URLs `ext::`; `tar --to-command` / `--use-compress-program` / `-I`; `fd --exec`; `rg --pre`; `zip -TT`; `fzf --preview` y acciones de `--bind` que ejecutan comandos; `less +…`.
- Las lecturas de archivos se restringen al workspace activo + los directorios de config y caché del usuario + las carpetas del plugin; las escrituras al workspace, la caché y la carpeta de datos del plugin (la carpeta de configuración de Pairee es de solo lectura).

Consulte la sección 13, *Aislamiento (Sandboxing), Modo Confiable y Protección del Modo Seguro*, en `docs/plugin-dev-guide-es.md` para la matriz completa.

---

## 10. Notas cross-platform

- `pairee.utils.target_os()` devuelve la cadena del SO en tiempo de compilación desde `std::env::consts::OS`. Úsela para gatear paths de código específicos del SO.
- `pairee.utils.target_family()` devuelve `"unix"`, `"windows"` o `"wasm"`. Prefiérala sobre `target_os` para chequeos de portabilidad.
- Las rutas de archivo en Pairee son siempre `std::path::Path`; nunca hardcodee `/` ni `\`. Los plugins reciben rutas como strings y deberían usar el separador apropiado de la plataforma (`package.config:sub(1,1)` en Lua lo da en la plataforma en ejecución).

---

## 11. Cheatsheet de migración

| Antiguo (M0 y anteriores) | Nuevo (M0+) | Notas |
|---|---|---|
| `pairee.app.cd(path)` | `pairee.emit("cd", path)` o `pairee.emit("cd", { path = path })` | La forma antigua sigue funcionando |
| `pairee.app.set_focus(side)` | `pairee.emit("set_focus", side)` o `pairee.emit("focus", side)` | La forma antigua sigue funcionando |
| `pairee.app.confirm(title, msg)` | `pairee.confirm({pos=..., title=title, body=msg})` | La forma antigua loguea deprecación; ambas abren el TUI real |
| `pairee.app.input(title, default)` | `pairee.input({pos=..., title=title, value=default, obscure=..., realtime=..., debounce=...})` | La forma antigua loguea deprecación; ambas abren el TUI real |
| `pairee.app.notify(title, msg, level)` | `pairee.notify({title=title, content=msg, level=level, timeout=...})` | La forma antigua sigue funcionando |
| (sin equivalente) | `pairee.which({cands=..., silent=...})` | Overlay real de teclas |
| (sin equivalente) | `pairee.cx.active.hovered` / `.selected` / `.cwd` | Userdata `File` dentro de `pairee.sync` |
| `pairee.fs.spawn(cmd, args)` | `pairee.Command(cmd):arg(...):output()` | Child con streaming + PIPED |
| (sin equivalente) | `pairee.file_cache(file, skip)` | M0 totalmente funcional |
| (sin equivalente) | `pairee.utils.target_os / target_family / time / hash` | M0 totalmente funcional |

Para el análisis de brechas original y lo que sigue abierto, consulte [`docs/technical/plugin-roadmap.md`](../../docs/technical/plugin-roadmap.md) (en inglés).

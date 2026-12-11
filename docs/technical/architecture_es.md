# Manual Técnico y de Arquitectura de Pairee

Este documento detalla el diseño de software, la organización de módulos, los flujos de ejecución y los patrones de desarrollo aplicados en el gestor de archivos **Pairee**.

---

## 🏛️ 1. Arquitectura Central y Estado Desacoplado

Pairee se rige bajo el principio fundamental de **separar estrictamente la lógica de negocio del motor de dibujado de la interfaz (TUI)**.

```mermaid
graph TD
    subgraph Motor Core
        A[pairee::run] --> B[AppConfig Loader]
        B --> C[AppContext Settings]
        C --> D[AppState Data]
        D --> E[fs::vfs Orígenes de Panel]
        D --> F[fs::transfer Motor de Transferencias]
    end
    subgraph Resolutor de Entrada
        G[Eventos de crossterm] --> H[keybindings::KeybindingResolver]
        H --> I[Enum Action]
        I --> J[app::actions::handle_action]
    end
    subgraph Capa de Renderizado UI
        J --> K[ui::layout Dibujo Frame]
        K --> L[Ratatui Terminal Backend]
    end
```

### 1.1 Estado Desacoplado de la Consola
El núcleo del gestor de archivos (lectura de directorios, ordenamientos, filtros de máscaras glob, procesos y colas de copiado) no importa librerías gráficas como `ratatui` ni interactúa con la salida de pantalla de forma directa.
* Todos los datos mutables se almacenan en `AppState` (`src/app/state/mod.rs`) y la configuración estática en `AppContext` (`src/app/context.rs`).
* Esto permite implementar pruebas unitarias rápidas de navegación, ordenación y selección sin requerir un emulador de terminal o mockeo de consola.
* Los escenarios de humo de punta a punta (`src/smoke_tests/`) usan el arnés de `src/test_harness/` (solo en compilaciones de prueba): un `Harness` ejecuta el estado real sobre un sandbox temporal (ambos paneles y todos los directorios del usuario, así nunca toca la configuración real), envía guiones de teclas como `h.keys("@copy Enter")` por el mismo despachador del bucle de eventos (`@acción` reproduce el atajo del keymap activo), espera los trabajos en segundo plano y pinta cuadros en un `TestBackend` para comprobar la pantalla. Cada entrada espera a los trabajos en segundo plano; `without_waiting_for_transfers` permite manejar la barra o el panel de un trabajo en curso y `wait_for_transfers` espera de forma explícita.

### 1.2 Bucle de Eventos Principal (`app::run`)
El flujo general de ejecución se comporta de la siguiente manera:
1. `src/main.rs` es un envoltorio fino `#[tokio::main]`; `pairee::run` (`src/run/mod.rs`) carga la configuración e inicializa `AppContext` y `AppState`.
2. `app::run()` activa el modo raw de la consola mediante `terminal::backend`.
3. Un bucle asíncrono monitoriza los eventos del sistema (pulsaciones de teclas y redimensionamientos) utilizando `terminal::events`.
4. El resolutor traduce la entrada de teclado en una acción de la aplicación.
5. La TUI pinta cuando el flag dirty está activo (actualización sincronizada DEC 2026; `clear` a pantalla completa solo en resize, al refrescar (`Ctrl+R`) o después de que otro programa use el terminal).

---

## ⌨️ 2. Motor de Resolución de Atajos de Teclado

Pairee desacopla las teclas físicas de las acciones dentro de la UI usando perfiles de teclado (`norton`, `standard`, `neovim`, `yazi` o uno propio en `keymaps/<nombre>.toml`).

### 2.1 Flujo de Resolución
Los eventos de teclado viajan en una única dirección:
1. `crossterm::event::KeyEvent` es capturado por el productor de eventos en segundo plano (`terminal::events`).
2. El evento se envía al resolutor de atajos: `KeybindingResolver::resolve(key_event)` (el keymap ya se cargó del TOML del preset activo; admite secuencias de varias teclas).
3. El resolutor devuelve un tipo estructurado `keybindings::actions::Action`.
4. El despachador de acciones procesa la acción lógica: `app::actions::handle_action(state, action, context, terminal_backend)`.

```rust
// keybindings/resolver/mod.rs (simplificado)
impl KeybindingResolver {
    pub fn new(config: &AppConfig) -> Self { /* load_keymap: preset + cambios del usuario */ }
    pub fn resolve(&mut self, key_event: KeyEvent) -> Option<Action> { /* keymap de los paneles */ }
}
```

El editor, el visor, el terminal, la línea de comandos y las listas tienen sus propios keymaps en el mismo resolutor.

---

## 🔄 3. Operaciones Asíncronas y Patrón Worker

Las tareas de lectura y escritura intensiva en disco (Copiar, Mover, Borrado Seguro, Eliminar) se delegan en un grupo de hilos de segundo plano administrados por `tokio` para evitar congelar la interfaz de usuario.

```mermaid
sequenceDiagram
    participant UI as Bucle UI / AppState
    participant Worker as fs::transfer::engine (Tarea Tokio)
    participant OS as Sistema de Archivos

    UI->>Worker: Lanza Tarea Asíncrona (orígenes, destino)
    Note over Worker: Ejecutando en segundo plano (Tokio pool)
    loop Copiado de Archivos
        Worker->>OS: Copia bloques / archivos
        Worker->>UI: Envía TransferEvent por un canal mpsc de tokio (ej. 15% completado, archivo_x.txt)
        UI->>UI: AppState actualiza el progreso y dibuja la barra o el panel de transferencias
    end
    Worker->>UI: Evento de fin del trabajo
    UI->>OS: Refresca paneles de directorios
    UI->>UI: Actualiza la barra o el panel de transferencias
```

### 3.1 Ciclo del Canal de Progreso
* **Lanzamiento:** `Action::Copy` abre el diálogo de transferencia (o envía el trabajo directamente si la confirmación está desactivada); `app::transfer_submit::submit_job` lo entrega a `TransferEngine`, que ejecuta los trabajos en cola uno tras otro en tareas de Tokio, cada uno con el backend que elige `backend::run_job`.
* **Procesamiento:** El trabajo enumera los archivos, comprueba las rutas y los destinos que ya existen, y lee y escribe los datos.
* **Notificación de Progreso:** El trabajo envía `TransferEvent` (`ScanProgress`, `FileProgress`, `FileCompleted`, `FileFailed`, ...) por un canal mpsc de tokio. El `TransferProgress` del trabajo guarda los totales:
  ```rust
  pub struct TransferProgress {
      pub current_file: String,
      pub files_scanned: usize,
      pub files_total: usize,
      pub files_completed: usize,
      pub files_failed: usize,
      pub files_skipped: usize,
      pub bytes_total: u64,
      pub bytes_transferred: u64,
      pub bytes_per_second: f64,
      pub eta_seconds: Option<u64>,
  }
  ```
* **Renderizado de Progreso:** En cada vuelta del bucle `process_transfer_events` aplica los eventos pendientes y `ui::transfer` dibuja la barra minimizada o el panel expandido.
* **Cierre:** Un evento de fin cambia el estado del trabajo y se releen los paneles.

---

## 🌐 4. Motor de Localización Centralizado

La traducción de la interfaz de usuario se implementa de manera estructurada para evitar la duplicación de literales y facilitar la traducción a nuevos idiomas.
* **Textos en Inglés por Defecto:** Todas las cadenas de texto nativas están centralizadas en el recurso embebido [en.toml](../../lang/en.toml) que `t(clave)` usa cuando al idioma activo le falta una clave.
* **Archivos Externos y Embebidos:** Los idiomas adicionales (como el Español) se embeben en el binario ([es.toml](../../lang/es.toml)) para dar soporte portable, y se pueden sobrescribir dinámicamente desde ficheros TOML de traducción externos en la carpeta `lang/` en el arranque.
* **Acceso Simple:** Los componentes visuales de la aplicación obtienen las traducciones llamando a la función `t("clave_de_traduccion")`. Si una traducción no se encuentra en el archivo cargado, se utiliza la cadena inglesa como alternativa por defecto.

---

## 🖥️ 5. Lanzador de Ventana Independiente (Standalone)

Pairee puede iniciarse de manera nativa sin requerir que el usuario abra una consola previamente:
* Con `--standalone`, `pairee::run` ejecuta `terminal::standalone::check_and_launch_standalone(&args)`.
* **En Windows:** abre una ventana de consola nueva con `start "Pairee" <exe> <args>`.
* **En Linux:** prueba en orden `x-terminal-emulator`, `gnome-terminal`, `konsole`, `xfce4-terminal`, `alacritty`, `kitty` y `xterm`, y si ninguno arranca sigue en el terminal actual.
* **En macOS:** abre Terminal.app con `osascript`.

---

## 🎨 6. Motor de Temas Visuales y Colores

* Los temas gráficos se configuran en archivos TOML independientes.
* Asocian elementos visuales lógicos (como `panel_border`, `selection_bg` o `popup_border`) a constantes de color del terminal (ej. `Color::Blue` o `Color::Rgb(r,g,b)`).
* `ui::theme_apply::parse_color` se encarga de parsear las cadenas de texto del archivo TOML para convertirlas en estilos nativos de `ratatui::style::Color` que se inyectan dinámicamente en los componentes durante el frame actual.
* **Resaltado de sintaxis** (`src/syntax/`, sin ratatui, solo el crate `regex`): resaltador propio de Pairee al estilo del editor micro. Cada lenguaje es un archivo TOML en `syntax/` (embebido por `builtin.rs`; leído por `definition.rs`) que indica cómo se detectan los archivos (nombres, un patrón de nombre, extensiones, un patrón de primera línea) y reglas (un patrón o palabras completas → un `SyntaxKind`: comentario, cadena, palabra clave, constante, función, tipo, operador, etiqueta) más regiones (patrones start / end / skip, con sus propias reglas y regiones anidadas). `grammar.rs` compila un lenguaje una sola vez, en el primer uso, aplanando las regiones en un vector; `highlight.rs` pinta una línea: el final de la región abierta o el primer inicio de subregión parte la línea, cada tramo toma el tipo de la región y luego sus reglas en orden (las posteriores pintan encima), y la lista de regiones abiertas es el estado que pasa a la línea siguiente. El `end` de una región puede usar las capturas del inicio (`${1}`, `template.rs`: se arma escapado y se compila al abrirse la región, con un LRU chico por región), `after` es un patrón sobre el texto anterior a un inicio (literales de expresión regular frente a división), e `include` resalta el texto interior con otro lenguaje: cada región abierta guarda el lenguaje que la declara, su final capturado y el lenguaje que incluye, así el estado de línea anida gramáticas (hasta 4 niveles incluidos) y el final de una región que incluye la cierra deje lo que deje abierto el lenguaje interior; `host` hace que los archivos de un lenguaje empiecen en otro (PHP dentro de HTML). `painter.rs` tiene las búsquedas y la pintura de una línea. El trabajo por línea está acotado (primeros 4 KiB, un presupuesto de búsquedas; el crate `regex` busca en tiempo lineal). `registry.rs` pone los archivos `<config>/syntax/*.toml` del usuario antes de los incorporados (el mismo nombre reemplaza), cargados al iniciar y recargados cuando cambia la carpeta (`app/syntax_reload.rs`, un monitor de carpeta de `fs::watch`) o con `reload_syntax_definitions`; los archivos inválidos se informan, nunca son fatales, y conservan el lenguaje que definían antes. La UI pinta cada tipo con los colores `[syntax]` del tema (`ResolvedTheme::syntax`). `SyntaxCache` resalta solo las líneas pedidas, guarda el estado de línea cada 64 líneas (se descarta desde la línea editada) y reinicia cerca de la pantalla tras un salto lejano. El editor vuelve a detectar el lenguaje tras "guardar como" y el diálogo de configuración aplica los cambios de resaltado a los editores y visores abiertos. El editor y el visor pintan las líneas con un único pintor por capas (`ui::styled_line`: sintaxis, luego coincidencias de búsqueda, luego selección).

---

## 🔄 7. Sistema de Actualización Automática

Pairee integra un sistema inteligente de detección y ejecución de actualizaciones de software, diseñado para funcionar sin interrupciones y adaptándose a múltiples plataformas y métodos de instalación.

### 7.1 Componentes del Módulo (`src/update/`)
El sistema está desacoplado en varios componentes de responsabilidad única:
* **Detector de Método (`detect/`):** `os.rs` identifica cómo fue instalado Pairee en el sistema del usuario de entre 13 métodos (como gestores de paquetes nativos de Linux, gestores de paquetes de Windows, instalador Inno Setup, tar.gz manual o zip manual); `types.rs` contiene `InstallMethod` con su etiqueta y, para las instalaciones con gestor de paquetes, el comando de actualización que se muestra (p. ej. `winget upgrade FittyAr.Pairee`).
* **Verificador (`checker.rs`):** Consulta de forma asíncrona la API de GitHub Releases para comprobar si existe una versión superior usando ordenamiento semántico (`semver`). Implementa una caché local en disco (`update_cache.json`) que dura 1 hora para evitar superar los límites de rate limit de la API.
* **Descargador (`downloader.rs`):** Descarga el archivo ejecutable o comprimido correspondiente en segundo plano, a memoria y de manera segmentada/streaming (con tamaño máximo y solo desde la URL oficial de releases de Pairee), calculando en tiempo real el progreso de la descarga y validando la integridad comparando su hash SHA-256 con el archivo `.sha256` de la release.
* **Verificador de firma (`signature.rs`):** Comprobación minisign obligatoria de los bytes descargados contra el archivo `.minisig` de la release, con la clave pública de Pairee fijada en el binario; el comentario de confianza debe nombrar el archivo (`file:<asset>`), de modo que un archivo bien firmado de otra release o plataforma se rechaza. El cliente del registro de plugins lo reutiliza.
* **Assets de release (`assets.rs`):** La única tabla de triple de destino de Rust a nombre de plataforma usado en los nombres de archivos de release (`pairee-X.Y.Z-linux-x64-musl.tar.gz`); también la compila `xtask` para los scripts de empaquetado.
* **HTTP y versiones (`http.rs`, `version.rs`):** `http.rs` es el constructor de clientes y el lector de cuerpos acotado que comparte con el registro de plugins; `version.rs` interpreta versiones de forma tolerante (semver, `X`, `X.Y`) y decide si una release es más nueva (también para `min_pairee` de los plugins).
* **Instalador (`installer/`):** `mod.rs` verifica el asset (SHA-256 y minisign, ambos obligatorios) en memoria y pasa ese mismo búfer al código de cada plataforma. `unix.rs` reemplaza el binario en ejecución con un renombrado atómico; `windows.rs` lanza el instalador Inno Setup o, para el zip manual, renombra aparte el `pairee.exe` en ejecución y renombra el nuevo en su lugar (restaurando el anterior si falla); `extract.rs` lee el binario del archivo verificado en memoria; `cleanup.rs` elimina restos de actualizaciones anteriores (el exe apartado, archivos temporales). Para gestores de paquetes, presenta el comando de consola adecuado.

### 7.2 Flujo de Ejecución y Tareas Asíncronas
1. **Verificación en el arranque:** Si `auto_update_check` está activo, se lanza un hilo Tokio en segundo plano al arrancar la aplicación.
2. **Notificación no invasiva:** Si se detecta una versión más nueva, se dibuja un indicador amarillo `▲ UPDATE` sobre la última celda de la barra de teclas de función.
3. **Diálogo interactivo:** Si el usuario selecciona el botón de actualizar en el menú Options o hace clic en el indicador, se abre un popup que muestra el registro de cambios (Changelog) y las opciones para "Actualizar ahora" ("Copiar comando" en instalaciones con gestor de paquetes), "Recordar más tarde" o "Ignorar versión" (se guarda en la configuración para no volver a notificarla). El popup también se abre solo cuando se encuentra una actualización y no hay ningún diálogo abierto.
4. **Descarga e instalación en vivo:** Si se inicia la actualización, se abre un popup de progreso de descarga que muestra el porcentaje y los megabytes recibidos y, al finalizar la descarga e instalación con éxito, solicita al usuario reiniciar la aplicación.

---

## 🗄️ 8. Orígenes de Panel (puerto VFS)

Los paneles nunca tratan de forma especial de dónde vienen sus entradas. `fs::vfs::Vfs` es el puerto (Ports & Adapters): `list`, `stat`, `open_read`, `write_file`, `mkdir`, `remove_*`, `rename`, más operaciones ya resueltas sobre ellas (`remove_all`, `mkdir_all`, `read_prefix`, `open_store` para el visor, `read_panel` para los listados) y los indicadores `Capabilities` (escribir, crear carpetas, eliminar, renombrar, atributos, herramientas locales, ejecutar comandos, enlaces). El recorrido de árboles (`fs::walk::Walker`) y los tamaños de carpetas (`fs::du::scan`) funcionan sobre cualquier `Vfs`. `attributes` / `set_attributes` sostienen el diálogo de Atributos (SFTP: `stat` / `setstat`).

| Adaptador | Dónde | Capacidades |
| :--- | :--- | :--- |
| `LocalVfs` | `fs/vfs/local.rs` | todo; los listados conservan el reintento con privilegios, los tamaños de carpetas la identidad de los enlaces duros, y el visor lee los archivos del disco por páginas |
| `SharedSshClient` | `fs/ssh/vfs.rs` | todo salvo herramientas locales; enlaces solo si el servidor los admite (una llamada SFTP por bloqueo) |
| `FtpVfs`, `WebDavVfs`, `S3Vfs` | `fs/remote/` | escribir, crear carpetas, eliminar y renombrar; sin herramientas locales, atributos, enlaces ni comandos |
| `ArchiveVfs` | `fs/archive/vfs.rs` | zip, tar (sin comprimir, gzip, bzip2, xz) y 7z: leer más escribir, crear carpetas y eliminar (se reescribe en un archivo temporal y se renombra de forma atómica); solo lectura para un archivo comprimido dentro de otro y para los formatos que se leen con 7-Zip (RAR, ISO...) |

**Conexiones remotas.** Paneles, transferencias (`TransferJob::remote`, `RemoteEndpoints`, `backend::remote`), el historial de operaciones y el refresco automático guardan un lugar remoto como `fs::remote::RemoteConn`: el adaptador (`Arc<dyn Vfs>`) más un `RemoteInfo` (tipo, servidor, puerto, usuario; nunca un secreto), sea cual sea el protocolo; así se copia y mueve entre cualquier par de extremos locales y remotos, y mover dentro de una conexión es un renombrado. Las conexiones guardadas son `config::settings::Connection` (`[[connections]]`; los `[[ssh_presets]]` antiguos se leen como SFTP); `fs::remote::open` conecta una (SFTP con el cliente SSH, las demás con la fábrica por URL `fs::remote::connect`). Sus secretos van al llavero (`config::credentials`: entradas `connection-id:<id>` más un índice; un error de lectura marca la conexión `secret_unread`, de modo que guardar nunca borra la entrada). El diálogo de conexiones (`ConnectionPromptState`) las crea, edita, elimina y conecta con el `JobSlot` `remote_connect`.

**Peticiones de credenciales.** Un trabajo en segundo plano que necesita un secreto (un inicio de sesión SFTP, FTP, WebDAV o S3; una clave SSH cifrada, también en fetch / pull / push de Git) lo pide con `credential_prompt`: un `Asker` envía la petición por un canal y bloquea el hilo del trabajo hasta la respuesta; del lado de la UI, `app::credential_requests` muestra cada una como un `CredentialPrompt` apilado sobre los diálogos abiertos y devuelve el secreto escrito, o `None` con Esc; si otro diálogo cierra la petición, vuelve a mostrarse. Las conexiones y los trabajos de red de Git (`app::git_ops`, a través de `git::remote::NetHooks`) reciben el `Asker` del estado que los inició; no hay uno global del proceso (los trabajos sin él usan `credential_prompt::nobody`). Las peticiones hechas desde el hilo que responde se rechazan en lugar de bloquearse.

Los cambios puntuales en un origen no local corren en segundo plano con `AppState::start_vfs_task`, que devuelve un comando de seguimiento para el hilo de la UI. F4 sobre una entrada remota (SFTP, FTP, WebDAV, S3) o de un archivo comprimido lo usa: `app::editor::remote` descarga el archivo a una carpeta temporal privada, el editor guarda un `RemoteOrigin` (origen, ruta, tamaño y fecha) y al guardar se sube la copia tras comparar el original con esos datos.

`PanelState::source` (`PanelSource`: `Local`, `Remote`, `Archive`) más `current_path` es la ubicación del panel. Las rutas dentro de un archivo comprimido son `archivo.ext/ruta/interior`, así que `..`, el historial y el título funcionan igual; `PanelSource::locate` cambia el origen cuando una relectura entra o sale de un archivo comprimido. Los listados, los tamaños de carpetas, la vista de uso de disco, el renombrado múltiple (y su deshacer), comparar y sincronizar, el visor y la Vista rápida pasan por el puerto, y `app::actions::fs_ops::capability` rechaza con un único mensaje las acciones que un origen no puede ejecutar.

Un archivo comprimido guardado dentro de otro se recorre en modo de solo lectura: `PanelSource::locate` pide a `ArchiveVfs::nested_at` la entrada comprimida que hay en la ruta, y el `ArchiveVfs` anidado lee sus datos con `archive::nested::ArchiveData`, que extrae la entrada a un archivo temporal en el primer uso (en el trabajo de listado), con un tope de 512 MiB, y conserva el archivo padre para poder salir. Los planes de transferencia rechazan las rutas por debajo de una entrada así.

Los formatos comprimidos son una segunda Strategy (`fs::archive::format::ArchiveReader`, un lector por formato) que comparten la extracción, el listado y la navegación. El Transfer Engine elige `backend::archive_vfs` cuando el origen o el destino de un trabajo está dentro de un archivo comprimido: las copias hacia fuera usan el extractor seguro (`ExtractGuard`), y las copias hacia un zip, tar o 7z y las eliminaciones dentro de él reescriben el archivo. Los destinos que ya existen pasan por `transfer::conflict_resolver::ConflictResolver`, el mismo que usa el trabajo local, que lee el destino a través de su `Vfs`. Todos los adaptadores pasan la misma batería de contrato (`fs/vfs/contract.rs`, una comprobación genérica por capacidad, instanciada por adaptador con `vfs_contract!`).

---

## 🗂️ 9. Pestañas de Carpetas

`PanelPair` guarda un `PanelTabs` por lado (`app/state/tabs/`): un `Vec<Tab>` ordenado y el índice activo. Cada `Tab` posee un `PanelState` completo (ruta y `PanelSource`, listado, cursor, selección, vista, orden, filtros, tamaños de carpetas y sus `JobSlot`), un título opcional y un `TabLock` opcional. `PanelPair::side()` / `AppState::get_active_panel()` devuelven el panel de la pestaña activa, así que el código que trabaja con "el panel" no cambió.

* **Enrutado:** cada pestaña tiene un `TabId` único y estable. Los trabajos en segundo plano viven en los `JobSlot` de la propia pestaña, `poll_panel_listings` recorre todas las pestañas y los trabajos iniciados fuera del panel (conexión remota) llevan el `TabId`; si la pestaña se cerró, el resultado se descarta.
* **Comandos:** `app/state/tab_ops.rs` y `app/actions/tabs.rs`. Una pestaña bloqueada se aplica en `refresh_tab`: si su ruta salió del bloqueo, vuelve a su carpeta y la nueva ubicación se abre en una pestaña contigua. Al cambiar de pestaña se relee la que pasa a mostrarse.
* **Dibujo:** `ui/tab_bar.rs` distribuye los títulos (primero se acortan los más anchos, luego una ventana alrededor de la pestaña activa) y registra cada celda en el mapa de zonas como `HitTarget::Tab(id)`; los clics se atienden en `app/mouse/tabs.rs`.
* **Persistencia:** `Tab::spec()` / `Tab::from_spec()` convierten a `TabSpec`, una estructura serde sin tipos de UI (incluye el elemento bajo el cursor y el nombre de la conexión guardada).
* **Sesión:** `app/session/` gestiona el inicio y la salida. `start()` aplica los valores de "Guardar configuración", luego `config::session::SessionFile` (`session.toml`, leído y escrito con `config::toml_store` como marcadores e historial) y por último las carpetas de la línea de comandos (`launch_args.rs`) en las pestañas visibles. Las pestañas remotas restauradas llevan un `PendingRemote` y se conectan desde su perfil la primera vez que se muestran (`session/remote.rs`, con el mismo `remote_connect` que el diálogo de conexión). `persist_on_exit()` guarda configuración, historial y sesión y devuelve la carpeta para `--cwd-file` / `--print-cwd`.

---

## 👁️ 10. Refresco automático de paneles

`fs::watch` observa carpetas; `app::auto_refresh` decide cuáles y aplica los cambios.

* **Observer:** un `DirMonitor` corre en su propio hilo por carpeta y notifica `DirChange { origin, dir, entries }` a un `ChangeSink` (un canal más `app::jobs::wake_event_loop`, el mismo `Notify` de los trabajos en segundo plano). Al soltar el monitor se detiene.
* **Strategy:** `ChangeStrategy` tiene dos implementaciones: `WatchStrategy` (`notify`, no recursivo salvo en una vista de rama, ignora accesos, los eventos perdidos se convierten en un cambio de toda la carpeta) y `PollStrategy` (compara `DirSignature`, fecha de modificación más número de entradas, cada `auto_refresh_poll_secs`). `strategy_chain` elige `[Watch, Poll]`, o `[Poll]` para las que marca `needs_polling` (unidades de red UNC/mapeadas y `\\wsl$` en Windows; montajes NFS/SMB, 9p, drvfs y FUSE de `/proc/mounts` en Linux). La cadena corre en el hilo del monitor, de modo que las comprobaciones lentas de red no bloquean la interfaz, y si no se puede observar se recurre al sondeo.
* **Agrupación:** `Coalescer` (puro, recibe el reloj) junta los cambios por carpeta y libera uno tras 250 ms sin cambios, o 2 s después del primero en una ráfaga continua.
* **Aplicación:** en cada vuelta del bucle `AppState::poll_auto_refresh` sincroniza los monitores con las carpetas de la pestaña activa de cada lado (se omiten las pestañas de archivos comprimidos y las carpetas que superan `disable_panel_update_object_count`; las SFTP solo con `auto_refresh_ssh`, por sondeo con `DirMonitor::start_polling`), así que se rearman al cambiar de carpeta, de pestaña o al cerrarla. Monitores, cambios y `Coalescer` usan como clave `WatchOrigin` (disco local o id de la conexión SFTP) más la carpeta, así que rutas iguales en dos sistemas de archivos no se mezclan. Un cambio relee cada pestaña que muestra esa carpeta en el mismo sistema de archivos con `refresh_tab_quietly` (el listado normal, que también recalcula Git; `quiet_listing` oculta "Cargando…"), invalida los tamaños de las carpetas cambiadas (`DirSizes::invalidate`, que las vuelve a medir) y se pospone si la pestaña sigue cargando.

## 🖱️ 11. Ratón

* **Captura:** `terminal::mouse` decide si el terminal reporta el ratón (`EnvProbe`: TTY, `TERM`, consola de Windows, `PAIREE_MOUSE`, `--no-mouse`) y es dueño del indicador de captura de todo el proceso. El bucle de eventos aplica `settings.mouse` (`auto`/`on`/`off`) y `toggle_mouse_capture` en cada vuelta; `terminal::suspend` suelta la captura (junto con el modo raw y la pantalla alternativa) mientras un proceso hijo usa el terminal.
* **Mapa de zonas:** cada frame registra qué dibuja dónde (`ui::hit`): los widgets llaman a `hit::register(area, HitTarget)` al dibujar, a través de un búfer thread-local que `draw_ui` guarda en `AppState::hits`, así los renderers no necesitan parámetros extra. El orden de dibujo es el orden de apilado; `begin_layer(Popup)` marca los diálogos. Ahí viven scrollbars, pestañas, filas de panel, menús, teclas de función y controles de diálogos.
* **Router:** `app::mouse::handle` busca el puntero en el último frame y actúa: los arrastres que él empezó (marcado de filas, divisor de paneles, mover/redimensionar diálogos, arrastre de archivos) conservan el puntero hasta soltar; después las scrollbars; después las pulsaciones (`ClickCounter` deriva el doble clic). Los diálogos son modales: un clic afuera cierra los transitorios (`Dialog::closes_on_outside_click`) como lo haría `Esc`. Donde una tecla hace lo mismo, el router despacha la `Action` de esa tecla.
* **Diálogos a través de sus teclas:** cada control registra las teclas que lo alcanzan y usan desde el foco actual (`PopupKeys`, `PopupRow { steps, focus }`, `PopupField`); `kit::mouse::FormFocus` las deriva de un `FormLayout`. El router las pulsa por el manejador de teclado del diálogo, y se detiene si el diálogo cambia, así ningún diálogo tiene estado propio de ratón.
* **Ubicación:** `ui::placement` aplica el desplazamiento y el tamaño extra del diálogo abierto dentro de las funciones de centrado, así todo diálogo centrado se mueve sin código propio; `app::mouse::dialog_drag` lo guarda por diálogo (profundidad + tipo) y retoma desde lo que el último frame pudo respetar.
* **Arrastrar y soltar:** `app::mouse::file_drag` convierte una pulsación sobre una fila en arrastre, `drop_target` resuelve la carpeta (o la línea de comandos) bajo el puntero y `fs_ops::transfer::start` recorre el camino de F5/F6 con los extremos remotos explícitos; `ui::drag_label` dibuja la etiqueta.
* **Tests:** `test_harness` tiene `click`, `double_click`, `right_click`, `middle_click`, `wheel`, `drag`, `hover`, `hit_cell` y `locate`; `smoke_tests::mouse` cubre el comportamiento, incluido un test de cobertura de diálogos. Los gestos se miden con el reloj de `MouseState` (`gesture::MouseClock`): el arnés usa uno manual, así cada pulsación es un gesto nuevo y `double_click` une sus dos pulsaciones sin importar cuánto tarde la máquina.

---

## 🪟 12. Diálogos

Cada diálogo es un tipo propio, listado una sola vez en `dialog_list!` (`app/state/popup/mod.rs`) como `Variante(Tipo)`. Todo lo demás se genera desde esa lista o lo responde el tipo:

* **Estado y entrada (`app`, sin ratatui):** el tipo implementa `app::state::popup::Dialog`: `key_handler` (la función que recibe las teclas mientras está arriba, con todo el `AppState`), `closes_on_outside_click`, `resizable`, `focused_field_mut` (pegado, y sin traducción del keymap `[list]` mientras se escribe), `scroll_mut` (qué mueve una scrollbar: `DialogScroll::Offset`, `Cursor` u `OffsetAndCursor`), `reads_raw_keys` y `passes_other_keys` (las teclas que el diálogo no usa llegan a los paneles). Los tipos de estado viven en `app/state/popup/` por familia (`messages`, `confirm`, `prompts`, `filters`, `editor_viewer`, `menus`, `tools`, `settings`, `git_prompts`, ...); su `impl Dialog` está junto al manejador de teclas en `app/input_popup/`. Las familias comparten un manejador cuando las teclas son las mismas (p. ej. `confirm_dialogs::handle::<T>` sobre el trait `Confirmation` para todas las preguntas Sí/No).
* **Dibujo (`ui`):** el tipo implementa `ui::popup::view::DialogView` (`render(&self, frame, &ViewCtx)`, donde `ViewCtx` lleva estado, contexto, tema y las áreas de pantalla y paneles). `ui::popup::view::render_dialog` se genera desde la misma lista, así que un diálogo sin vista no compila.
* **Un solo punto de despacho:** `define_popup_type!` convierte la lista en `PopupType` (el pattern matching, `Clone` y `Debug` siguen funcionando), `PopupType::dialog()` / `dialog_mut()` (el único match sobre todos los diálogos), `From<Tipo> for PopupType` y `DialogKind` (acceso tipado: `DialogStack::top_as::<T>()`, `top_mut_as`, `pop_as`). Es un despacho por enum en lugar de `Box<dyn Dialog>`: el conjunto es cerrado y conocido al compilar, el dibujo queda en la capa de UI sin un registro en tiempo de ejecución y el estado de los diálogos sigue derivando `Clone`.
* **Agregar un diálogo:** su tipo, `impl Dialog`, `impl DialogView` y una línea en `dialog_list!`. Ningún match central cambia.
* **Pila:** `DialogStack` guarda los diálogos abiertos; el de arriba recibe teclas y ratón, y todos se dibujan de abajo hacia arriba (los de abajo sin zonas de ratón, `hit::muted`, y en su propia posición, `placement::unplaced`). `replace` abre un diálogo solo; `push` / `pop` anidan uno cuando el de abajo sigue siendo válido: la máscara y el árbol de carpetas de Copiar / Mover, cada prompt de Git sobre el panel de Git, la lista de pantallas (F12) sobre los diálogos de la pantalla actual, el selector de plugin de desarrollo sobre el Gestor de plugins, los diálogos de colores sobre el de configuración (al guardar también actualizan su borrador, así Aceptar no los deshace) y los mensajes sobre cualquier diálogo.

---

## 🔭 13. Vistas sobre los archivos

Cuatro funciones leen los archivos de los paneles; su núcleo vive fuera de `ui` y las pantallas solo lo dibujan.

* **Vista de rama** (`branch_view`): `PanelState::branch_view` hace que el trabajo de listado llame a `fs::list::branch::read_branch`, que recorre la carpeta con el `Walker` compartido (cualquier `Vfs`, enlaces listados pero no recorridos, carpetas ocultas podadas si no se muestran, cancelable) y nombra cada archivo por su ruta relativa. El trabajo informa los archivos encontrados (`JobSlot<PanelListing, ListingProgress>`) para el título del panel. `start_refresh` la desactiva cuando el panel sale de la carpeta; los estados de Git usan la ruta relativa completa; renombrar trabaja en la carpeta del archivo. `TabSpec::branch_view` la conserva en `session.toml` y la actualización automática vigila todo el árbol (`MonitorPlan::recursive`: `notify` recursivo, o una firma acotada del árbol, `DirSignature::read_tree`, al sondear o en SFTP).
* **Frecencia de carpetas** (`config::frecency`): `FrecencyStore` clasifica las carpetas como zoxide (rango +1 por visita, ponderado ×4 / ×2 / ×½ / ×¼ según la antigüedad de la última visita, todos los rangos reducidos al superar un total de 10 000, como mucho 500 carpetas) y busca con `nucleo-matcher` (todas las palabras deben coincidir; primero las carpetas cuyo nombre coincide con la última). `start_refresh` registra cada carpeta local en la que entra un panel. Se carga y se escribe (de forma atómica, `toml_store`) solo con `save_folders_history` activado. La lista para saltar a carpetas (`app::folder_jump`) y `z <palabras>` en la línea de comandos (`app::input::cli_cd`) la usan.
* **Diferencias** (`crate::diff`): un modelo, `DiffDocument` (líneas con tipo y números de línea), construido desde un parche unificado (Git) o desde dos textos con `similar` (`diff::text`), más una disposición lado a lado. `diff::files::compare_files` lee dos archivos por su `Vfs`, los decodifica como el visor y los compara por líneas, o compara tamaños y hashes BLAKE3 para binarios o archivos de más de 8 MiB. `DiffViewer` (estado) y `ui::popup::diff_view::DiffBox` (dibujo) sirven al diff de Git y a Comparar archivos.
* **Buscador de duplicados** (`app::dupes`): ejecuta `fs::dupes::find_duplicates` en un `JobSlot` con progreso, lee las fechas de modificación de los duplicados y guarda las marcas; `fs::dupes::keep` elige la copia que se conserva (primera, más nueva, más antigua) y quita del informe los archivos eliminados. Eliminar usa el flujo de borrado habitual; `TransferJob::ran_on` indica si un borrado terminado afecta a la fuente analizada (compartido con la vista de uso de disco).

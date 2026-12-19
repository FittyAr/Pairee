# Guía de Usuario y Configuración de Pairee

Esta guía cubre la compilación, instalación, personalizaciones y formatos de temas gráficos personalizados para **Pairee**.

---

## 🛠️ 1. Compilación e Instalación

### Compilación
Compile el ejecutable desde el directorio raíz usando Cargo:
```bash
# Compilación en modo Debug (incluye símbolos)
cargo build

# Compilación en modo Release (optimizado y sin logs de depuración)
cargo build --release
```
El archivo ejecutable compilado estará ubicado en:
* **Windows:** `target/release/pairee.exe`
* **Linux/macOS:** `target/release/pairee`

### Instalación
Puede copiar el ejecutable a una ruta del sistema (ej. `/usr/local/bin/` o `C:\Windows\System32\`) o ejecutarlo directamente desde la carpeta compilada.
Asegúrese de colocar los directorios `lang/` y `help/` junto al ejecutable o en el directorio de recursos compartidos del sistema (`/usr/share/pairee/` en Linux) para que las traducciones y los manuales se carguen correctamente.

En el **primer arranque** (config nueva) Pairee pregunta el preset de teclado: **Norton Commander**, **Standard** (teclas del Explorador de Windows / VS Code / Total Commander), **Neovim** o **yazi**. Enter elige; Esc deja Norton. Luego se cambia en Ajustes → Interfaz → preset de teclas.

---

## 🎨 2. Temas de Color Personalizados (TOML)

Los archivos de tema se cargan desde `%APPDATA%/FittyAr/Pairee/config/themes/` (Windows), `~/.config/FittyAr/Pairee/themes/` (Linux) o `~/Library/Application Support/FittyAr/Pairee/themes/` (macOS) en formato TOML, un archivo por tema: `themes/<nombre>.toml` es el tema que se elige por nombre en los ajustes. Hay dos temas integrados, `slate` (el predeterminado) y `classic_blue`; un archivo con el mismo nombre reemplaza al integrado.

### Estructura de Propiedades de Tema
Los colores son claves planas al principio del archivo. `name` y todos los colores siguientes son **obligatorios**: un archivo al que le falta alguno (o con un error de sintaxis) se ignora, se usa el tema integrado y se informa del error. Solo `marked_bg`, `[syntax]` y `[ui]` son opcionales, y cualquier entrada que falte dentro de ellas conserva su valor por defecto.
```toml
name = "mi_tema"

panel_bg = "#0E1725"        # Fondo del panel ("Reset": el del terminal)
panel_fg = "#E6EDF3"        # Texto del panel
panel_border = "#4F86A8"    # Borde del panel
selection_bg = "#1AA4D7"    # Fondo de la línea del cursor
selection_fg = "#0E1725"    # Texto de la línea del cursor
marked_fg = "#FFD75F"       # Elementos marcados, en negrita
marked_bg = "#4A3D0C"       # Fondo de los elementos marcados (opcional, por defecto "Reset")
header_bg = "#0E1725"       # Fondo del encabezado de ruta
header_fg = "#1AA4D7"       # Texto del encabezado de ruta
cli_bg = "Reset"            # Fondo de la línea de comandos
cli_fg = "#E6EDF3"          # Texto de la línea de comandos
fkey_num_fg = "#FFFFFF"     # Barra de teclas F: número
fkey_text_fg = "#0E1725"    # Barra de teclas F: etiqueta
fkey_bg = "#1AA4D7"         # Fondo de la barra de teclas F
popup_bg = "#16233A"        # Fondo de los diálogos
popup_fg = "#E6EDF3"        # Texto de los diálogos
popup_border = "#4F86A8"    # Borde de los diálogos

[syntax]                    # Resaltado del editor y del visor (opcional)
comment = "#6E8394"
string = "#7EE787"
keyword = "#D2A8FF"
constant = "#FF9E64"        # Números, true / false, escapes
function = "#F5C542"
type_name = "#56D4DD"
operator = "#A9B8C6"
tag = "#58A6FF"             # Etiquetas de marcado, títulos, enlaces

[ui]                        # Colores semánticos de diálogos, etiquetas y barras de progreso (opcional)
accent = "#1AA4D7"
warning = "#F5C542"
danger = "#E5484D"
error = "#FF6B6B"
success = "#3FB950"
muted = "#5C6F7E"
# también: accent_alt, warning_alt, success_alt, secondary, info, link, special, strong, badge_fg, alert_bg
```
Los valores mostrados son los del tema integrado `slate`: el azul del logo de Pairee sobre su azul marino. Un archivo marcado tiene su propio fondo y texto en negrita, así nunca se confunde con un tipo de archivo de un color parecido, y el cursor sobre un archivo marcado es una barra del color de marca. El significado de cada entrada de `[ui]` está en *Grupos de color* en la referencia de configuración, donde esos mismos colores también se editan desde Pairee.

Colores soportados: `Black`, `Red`, `Green`, `Yellow`, `Blue`, `Magenta`, `Cyan`, `Gray`, `DarkGray`, `White`, las variantes `Light` (`LightRed`, `LightGreen`, `LightYellow`, `LightBlue`, `LightMagenta`, `LightCyan`), `Reset` (el color propio del terminal) y hexadecimal `#RRGGBB`. Los nombres no distinguen mayúsculas; un nombre desconocido se muestra como `Reset`. Los colores con nombre son los propios del terminal, así que cada terminal los dibuja a su manera; los colores `#RRGGBB` se ven igual en todos, y en un terminal sin color de 24 bits pasan al más cercano de sus 256 o 16 colores (Ajustes → Colores → *Colores de la terminal*).

---

## 🌐 3. Uso de Pairee sobre SSH y Teclas Modificadoras (Ctrl / Alt)

Al usar **Pairee** de forma remota a través de conexiones SSH, notará que mantener presionados los botones físicos `Ctrl` o `Alt` no actualiza de forma automática la barra inferior de teclas F. Esta es una limitación inherente al protocolo SSH y a los terminales estándar, que solo envían secuencias de bytes cuando se realiza una combinación completa (no envían eventos cuando los modificadores se presionan o liberan por separado).

Para solventar esta limitación, se han implementado diferentes alternativas:

### 3.1 Rotación Manual de Modificadores (Sin Software de Terceros)
Puede presionar **`Ctrl+Alt+k`** (acción "Ciclar modificadores de la barra de teclas", `cycle_fkeys_modifiers`; asignada en el preset Norton y en los presets Neovim y yazi, que heredan sus teclas, y sin tecla en Standard, donde puede asignarla en la lista de atajos) para rotar visualmente los estados de la barra de teclas F inferior (`Ctrl+p` no hace esto: en Norton cambia al panel inactivo, y `Ctrl+P` abre la paleta de comandos):
* **Primera pulsación**: Bloquea la barra en la vista de **CONTROL** (ej. F3: Nombre, F4: Extensión).
* **Segunda pulsación**: Bloquea la barra en la vista de **ALT** (ej. F3: Ver, F4: Editar).
* **Tercera pulsación**: Bloquea la barra en la vista de **SHIFT** (ej. F1: Comprimir, F6: renombrar).
* **Cuarta pulsación**: Restaura la vista por defecto de la barra.

Las filas del panel muestran siempre lo que el mapa de teclas activo asigna a `F1`…`F12` con cada modificador.

*Nota: Todas las combinaciones siguen funcionando perfectamente aunque la barra no las muestre. Por ejemplo, al presionar `Ctrl+F3` se ordenará la lista por nombre y al presionar `Alt+F1` se abrirá el selector de discos izquierdo al instante.*

### 3.2 Detección Física (Mediante Reenvío X11)
Si desea que la barra cambie automáticamente al mantener presionados físicamente los botones `Ctrl` o `Alt`, puede activar el **Reenvío X11** (X11 Forwarding) en su conexión SSH. Al hacer esto, **Pairee** consultará al servidor gráfico X11 local el estado físico de su teclado.

A continuación, se detalla cómo configurarlo según su software de conexión:

#### 💻 Host en Windows
* **MobaXterm (Recomendado y más sencillo)**:
  Incluye un servidor X11 integrado de fábrica. Solo debe crear una nueva sesión SSH y MobaXterm habilitará el reenvío gráfico automáticamente.
* **Windows Terminal / PowerShell / CMD (con VcXsrv)**:
  1. Instale **VcXsrv** (o **Xming**).
  2. Ejecute **XLaunch** (VcXsrv) con la siguiente configuración:
     - *Multiple windows*
     - Display number: `0`
     - **Crucial**: Marque la opción **"Disable access control"** (para dar permisos de conexión al contenedor o servidor remoto).
  3. Conéctese desde su consola ejecutando:
     ```cmd
     ssh -Y usuario@servidor -p puerto
     ```
* **PuTTY**:
  1. Despliegue **Connection** -> **SSH** -> **X11** en el panel de configuración.
  2. Marque la casilla **"Enable X11 forwarding"**.
  3. Escriba `localhost:0` en **X display location**.
  4. Asegúrese de tener VcXsrv ejecutándose de fondo antes de abrir la conexión.

#### 🍎 Host en macOS
* **XQuartz**:
  1. Instale **XQuartz**.
  2. Ejecute XQuartz, abra *Preferencias* -> *Seguridad* y marque la casilla **"Allow connections from clients"**.
  3. Conéctese desde la terminal usando:
     ```bash
     ssh -Y usuario@servidor -p puerto
     ```

#### 🐧 Host en Linux
* Los sistemas Linux tienen soporte X11 nativo de fábrica. Solo debe conectarse con:
  ```bash
  ssh -Y usuario@servidor -p puerto
  ```

---

## 🔌 4. Gestor de Plugins (Manual de Usuario)

Pairee cuenta con un potente motor de plugins integrado basado en el lenguaje de scripting Lua. Los plugins se ejecutan dentro de un entorno seguro y aislado (sandbox) para proteger la integridad de su sistema de archivos.

### 4.1 Abrir el Gestor de Plugins
Puede acceder al gestor de plugins seleccionando **Barra de menú → Archivos → Comandos plugin**. Su tecla es `F11` (el preset Estándar no le asigna ninguna).

La ventana emergente presenta dos pestañas principales entre las que puede cambiar presionando la tecla **`Tab`**:

---

#### Pestaña 1: Plugins Instalados
Muestra una lista con todos los plugins instalados localmente, también los desactivados.

##### Indicadores de Estado (Badges):
* **`[M]` (Copiado a mano):** La carpeta del plugin se copió a mano en la carpeta de plugins (como indica la sección "Probar su complemento localmente" de la guía de plugins), así que no está en `plugins.lock`. Se carga como cualquier otro plugin, empieza como no confiable (aislado) hasta que le dé confianza con `t`, y se puede activar, desactivar y desinstalar; no tiene origen en el registro, así que no se puede anclar y nunca se actualiza (`p` y `u` lo explican). Pairee no lo agrega a `plugins.lock`: ese archivo sólo lista lo que Pairee instaló y verificó con hashes, y `pairee plugin verify` sigue informando esas carpetas como nunca verificadas.
* **`[P]` (Pinned):** El plugin está anclado a su versión actual. No se actualizará de manera automática al ejecutar actualizaciones globales.
* **`[T]` (Trusted):** El plugin tiene permisos de ejecución extendidos ("Modo de Confianza"). Los plugins que no muestran esta etiqueta se ejecutan en modo estrictamente restringido (sandbox), sin acceso a la red ni a comandos arbitrarios del sistema operativo.
* **`[-]` (Desactivado):** El plugin está instalado pero no se carga; no se ejecuta nada de su código ni de sus hooks.
* **`[▲]` (Update Available):** Indica que existe una versión más reciente de este plugin disponible en el repositorio central. La pestaña se abre al instante con lo que hay en disco, sin consultar el registro, así que esta marca aparece una vez consultado el registro: al abrir la pestaña de búsqueda, al presionar `r` o por una consulta de los últimos 15 minutos. Hasta entonces el panel de detalles dice *Sin comprobar*.

##### Controles de Teclado:
* **`c` / `C` / `Enter`:** Edita los ajustes del plugin seleccionado: un formulario con una casilla o un campo por ajuste (Espacio alterna, Enter guarda, Esc cancela; Predeterminados restaura los valores del plugin). Los valores se comprueban contra su tipo y se aplican de inmediato.
* **`t` / `T`:** Cambia (activa/desactiva) el estado de confianza (Trusted) del plugin seleccionado en la configuración.
* **`e` / `E`:** Activa o desactiva el plugin seleccionado.
* **`s` / `S`:** Activa o desactiva el Modo Seguro global para todos los plugins.
* **`r` / `R` / `Ctrl+R`:** Consulta ahora el registro en busca de actualizaciones (vuelve a descargar su índice).

La confianza corresponde al código en el que confió. Cuando el código de un plugin viene de otro origen, su confianza se restablece y se ejecuta aislado hasta que vuelva a darle confianza, y el mensaje de la instalación (o un aviso al iniciar Pairee o al abrir el Administrador de plugins) lo indica: instalarlo o actualizarlo desde el registro sobre una copia hecha a mano o instalada localmente, instalar código local sobre un plugin del registro, o reemplazar a mano la carpeta de un plugin del registro (entonces aparece como `[M]`). Actualizar desde el registro un plugin del registro conserva su confianza.

Los cambios de confianza, activación y Modo Seguro se guardan y se aplican al instante: Pairee recarga sus plugins con la nueva configuración. Si `config.toml` no se puede leer, los plugins se ejecutan en Modo Seguro hasta que se corrija. Las descargas del registro se comprueban con las firmas minisign del registro: un archivo sin una firma válida, o un índice de más de 30 días, se rechaza (`[security] registry_require_signature` y `registry_max_age_days` en `config.toml`).
* **`p` / `P`:** Ancla (Pin) o desancla la versión actual del plugin en `plugins.lock`.
* **`u`:** Actualiza el plugin seleccionado a la versión más reciente en segundo plano. Un cuadro de mensaje le avisa cuando termina (o por qué falló).
* **`U`:** Actualiza todos los plugins instalados (que no estén anclados) de forma masiva en segundo plano.
* **`Del` / `d` / `D`:** Desinstala por completo el plugin seleccionado y lo elimina de su disco. Si la carpeta del plugin es un enlace (una copia en desarrollo enlazada en la carpeta de plugins), sólo se borra el enlace.

---

#### Pestaña 2: Buscar en el Registro (Search Registry)
Permite buscar e instalar nuevos complementos desde el repositorio central oficial de Pairee. El índice del registro se descarga (y se verifica su firma) la primera vez que se abre esta pestaña y se reutiliza durante 15 minutos; instalar y actualizar siempre lo descargan y verifican de nuevo.

##### Controles de Teclado:
* **`Ctrl+R`:** Vuelve a descargar el índice del registro (también tras un error).
* **`/`:** Activa la edición del cuadro de búsqueda en la parte superior (el borde se iluminará en amarillo indicando que está listo para escribir).
* **`Escribir caracteres` / `Backspace`:** Modifica el texto de su consulta de búsqueda.
* **`Enter`:** Termina la escritura y vuelve a la lista de resultados (la lista se filtra mientras escribe, con el índice ya descargado). `Esc`, en cambio, borra el texto.
* **`i` / `I`:** Instala el plugin seleccionado del listado de resultados de búsqueda. El proceso se ejecuta en segundo plano y le mostrará un cuadro de mensaje cuando termine.

---

### 4.2 Desarrolladores de Plugins
Si desea escribir sus propios complementos, auditar la arquitectura de seguridad o colaborar con el registro oficial, le invitamos a habilitar el **Modo Desarrollador** en el panel de Configuración (`F9` → **Opciones → Configuración**, pestaña 4: Idioma y Plugins). Esto activará la tercera pestaña (**Herramientas de desarrollo / Developer Tools**) en el Gestor de Plugins y le permitirá configurar su propio directorio de desarrollo personalizado (`plugins_dev_dir`; por defecto la carpeta `plugins-dev` junto a la carpeta de plugins, nunca la carpeta de plugins misma, para que *Instalar local* pueda copiar un plugin desde ella).

#### Herramientas de Desarrollo Disponibles:
* **Seleccionar Plugin Activo (Opción 0):** Abre un modal interactivo con la lista de plugins detectados en el sistema. Escanea tanto la carpeta de desarrollo (`plugins_dev_dir`) como las rutas actuales de los paneles activos (Panel 1 y Panel 2) en busca de un archivo `manifest.toml`, permitiéndole elegir con facilidad el plugin sobre el que desea trabajar.
* **Inicializar plantilla (Opción 1):** Crea un esqueleto de plugin en su directorio de desarrollo con los archivos mínimos necesarios (`manifest.toml`, `main.lua` y traducciones en `lang/en.toml`). Después, selecciónelo en la Opción 0; mientras haya un plugin seleccionado, esta opción está deshabilitada.
* **Verificar (Lint) (Opción 2):** Comprueba el manifiesto del plugin seleccionado, que exista `main.lua`, las llamadas que el sandbox no permite (`os.execute`, `io.open`, `dofile`...) y las teclas sugeridas que un preset ya usa. No comprueba la sintaxis Lua.
* **Empaquetar (Opción 3):** Prepara un clon local temporal de la rama oficial `plugin-registry`, valida los archivos de metadatos, copia todos los componentes del plugin a la rama, añade/actualiza su entrada de catálogo en el archivo maestro `registry/index.toml` (solo metadata) e incrusta la lista de archivos con sus hashes SHA-256 en la copia de su manifiesto. Si no incluye un archivo de licencia, genera un archivo `LICENSE` MIT estándar y lo asocia automáticamente. Además, muestra claramente en pantalla la ruta del directorio de la caché local donde se empaquetó.
* **Instalar plugin local en desarrollo (Opción 4):** Copia de inmediato su plugin en desarrollo a la carpeta de ejecución local de Pairee y lo registra en el archivo `plugins.lock`. Esto hace que aparezca al instante en su lista de "Plugins Instalados" (Pestaña 1) para que pueda probar sus funciones directamente en la interfaz.
* **Enviar plugin (GitHub PR) (Opción 5):** Solicita una descripción del commit e inicia el proceso de envío.
   - **Con Token de GitHub:** Sube una rama nueva `plugin/<nombre>-<versión>` y abre una Pull Request contra `plugin-registry`: desde su fork de `FittyAr/Pairee` (creado automáticamente) o, si es dueño de ese repositorio o puede subir cambios a él, desde una rama nueva y sin usar del propio repositorio. Nunca sube a `plugin-registry`, `master` ni `main`, así que todo envío pasa por revisión.
   - **Sin Token de GitHub (Manual):** Realiza un commit git local en la carpeta temporal e indica exactamente qué comandos ejecutar en su terminal para realizar el push y abrir la Pull Request manualmente.
   - **Nota sobre Seguridad:** El token se muestra como `*` mientras lo escribe. Nunca se almacena en el disco ni en variables de entorno persistentes; solo se utiliza de forma transitoria en memoria durante la transacción de red.
* **Abrir carpetas (Opciones 6 a 8):** Abren en el panel activo la carpeta del plugin (6), la del paquete (7) o la del envío (8).

Para obtener guías técnicas en profundidad:
* 📚 [**Guía de Desarrollo de Plugins en GitHub**](https://github.com/FittyAr/Pairee/blob/master/docs/plugin-dev-guide-es.md)
* 🛠️ [**Diseño Técnico de la Arquitectura de Plugins**](https://github.com/FittyAr/Pairee/blob/master/docs/technical/plugin-system-design-es.md)
* 📂 [**Especificación del Registro Central de Distribución**](https://github.com/FittyAr/Pairee/blob/master/docs/technical/plugin-registry-spec.md)

---

## 🧭 Sesiones y Línea de Comandos

### Restaurar la sesión
Con **Restaurar la última sesión** (`restore_session`, **Opciones → Configuración → Interfaz**, activado por defecto) Pairee guarda la sesión en `session.toml` dentro de la carpeta de configuración al salir y la reabre en el siguiente inicio: todas las pestañas de ambos paneles (carpeta, archivo comprimido, vista, orden, filtro, nombre, bloqueo y el elemento bajo el cursor), la pestaña visible de cada lado, el lado activo, la visibilidad de los paneles y la Vista rápida.

* Una carpeta que ya no existe abre su carpeta padre existente más cercana.
* Las pestañas remotas (SFTP, FTP, WebDAV, S3) se guardan con el nombre de su conexión guardada (nunca la contraseña) y solo se reconectan cuando la pestaña se muestra. Si la conexión ya no existe o falla, la pestaña queda en su carpeta personal y un aviso explica el motivo. Las conexiones que no estaban guardadas se restauran como su carpeta personal.
* Un `session.toml` dañado se ignora (se guarda una copia como `session.toml.bak` y se registra un aviso).
* **Guardar configuración** solo guarda los valores por defecto (vista, orden, visibilidad de paneles) que se usan cuando no hay sesión que restaurar.

### Argumentos de línea de comandos
```
pairee [--cwd-file <archivo>] [--print-cwd] [--no-mouse] [--standalone] [<carpeta izquierda> [<carpeta derecha>]]
```
* `<carpeta izquierda>` / `<carpeta derecha>` se abren en la pestaña visible de cada panel y tienen prioridad sobre las carpetas restauradas (las demás pestañas se conservan). Un archivo abre su carpeta con el cursor sobre él.
* `--cwd-file <archivo>` escribe al salir la carpeta del panel activo en `<archivo>` (vacío en paneles remotos), para que una función de la shell haga `cd` allí.
* `--print-cwd` imprime esa carpeta por la salida estándar al salir.
* `--no-mouse` arranca sin capturar el ratón, diga lo que diga la configuración.
* `--standalone` abre Pairee en una ventana de consola nueva y dedicada.
* `--version` (`-V`) muestra la versión instalada y termina.
* `--help` (`-h`) muestra las opciones y los subcomandos (`plugin`, `developer`, `keymap`); `pairee <subcomando> --help` muestra los comandos de cada uno.

### Cambiar la carpeta de la shell al salir
Añada una de estas funciones al perfil de su shell e inicie Pairee con `p`:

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

## 📖 5. Manuales de Integración Avanzada

Para módulos más complejos y detallados, por favor consulte sus manuales específicos:
* **Conexiones remotas (SFTP, FTP, FTPS, WebDAV, S3):** Consulte el [Manual de Conexiones Remotas](ssh_sftp.md).
* **Integración con Git:** Consulte el [Manual de Integración con Git](git_integration.md).
* **Detalle de Ajustes de Configuración:** Consulte el [Manual de Ajustes de Configuración](configuration_details.md).
* **Atajos de Teclado del Sistema:** Consulte la [Guía de Atajos de Teclado](keyboard_shortcuts.md).
* **API Lua de Plugins:** Consulte la [Referencia de la API Lua de Plugins](plugins.md) para conocer el namespace `pairee.*` completo (incluyendo los nuevos `pairee.emit`, `pairee.confirm`, `pairee.input`, `pairee.which`, `pairee.notify`, `pairee.file_cache` y `pairee.utils.*` de la evolución M0 del sistema de plugins).


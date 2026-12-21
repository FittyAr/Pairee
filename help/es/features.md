# Manual de Referencia de Funciones de Pairee

Este manual proporciona una descripción detallada de las funciones interactivas, utilidades e integraciones principales disponibles en **Pairee**.

`F1` abre esta ayuda donde usted está: en el visor, el editor o una pantalla de terminal muestra su sección, y sobre un diálogo (copiar, buscar, el panel Git, la configuración...) la página o sección que lo explica; `Esc` vuelve al diálogo. En los paneles abre la lista de páginas.

Los éxitos (un commit, la configuración guardada, una ruta copiada...) se avisan con un mensaje breve en la esquina inferior derecha que se va solo a los pocos segundos, sin cuadro que cerrar.

---

## 🖥️ 1. Vistas de Paneles y Diseños Personalizados

Pairee utiliza un diseño clásico de doble panel para la navegación de carpetas y gestión de archivos, permitiendo tener dos directorios a la vista de forma simultánea.

### 1.1 Modos de Visualización del Panel
Puede configurar cada panel de forma independiente para mostrar archivos usando diferentes niveles de detalle:
* **Brief (Breve):** Muestra solo nombres de archivos en múltiples columnas. Ideal para directorios que contienen miles de archivos.
* **Medium (Medio):** Muestra nombre, extensión y tamaño.
* **Full (Completo):** Nombre, tamaño y fecha de modificación.
* **Detailed (Detallado):** Nombre, permisos (`rwx`), propietario y tamaño.
* **Wide (Ancho):** Listado de nombres ensanchado con detalles mínimos.
* **Descriptions (Descripciones):** Renderiza el nombre del archivo junto con la descripción cargada desde listas `Descript.ion`.
* **FileOwners:** Lista los archivos con su propietario (Linux y macOS).
* **FileLinks:** Muestra los archivos junto con el número de enlaces duros.
* **AltFull:** Las mismas columnas que Full.

En todas las vistas una marca antes del nombre dice qué es cada entrada: `/` una carpeta, `~` un enlace simbólico a una carpeta, `@` un enlace simbólico a un archivo y `!` un enlace roto (su destino no existe; paneles locales y SFTP), que además se muestra en el color de error. En los paneles locales `|` marca una tubería con nombre (FIFO), `=` un socket y `#` un dispositivo, como `ls -F` (*Marcar tuberías, sockets y dispositivos* en **Configuración → Panel**). `Intro` o `F3` sobre un enlace roto lo dicen en un cuadro de error en lugar de abrir el visor. Con *Resaltado de archivos* activo, los archivos comprimidos (`.zip`, `.7z`, `.rar`, `.tar`, `.gz`, `.tgz`, `.tar.xz`, `.tbz2`, `.zst`...) tienen todos el mismo color.

### 1.2 Visibilidad e Intercambio de Paneles
* **Alternar Panel Izquierdo/Derecho:** Muestra u oculta de manera individual el panel izquierdo o derecho para centrarse en una sola ruta de directorio.
* **Alternar Ambos Paneles** (`Ctrl+O`): Oculta ambos paneles y muestra, como la pantalla de usuario de Far, lo que imprimió el último comando ejecutado en una pantalla de terminal, bajo *Salida de: comando*, aunque su pantalla ya se haya cerrado (y se sigue llenando mientras corre). La misma tecla devuelve los paneles. *Mostrar la salida del último comando tras los paneles ocultos* (**Configuración → Panel**) la desactiva y deja el área vacía.
* **Intercambiar Paneles:** Intercambia instantáneamente las rutas de los paneles izquierdo y derecho.
* **Información de archivo** (*Panel de info.* en el menú Izquierda / Derecha; `Ctrl+L` en Norton, `K` en Neovim, `i` en yazi): el nombre, tipo (archivo, carpeta, enlace, tubería, socket o dispositivo), tamaño, fecha (escrita como en el panel), ruta y, en el disco local, permisos, dueño y grupo de la entrada bajo el cursor, luego los totales de la carpeta y el espacio libre de su disco. Ocupa el lugar del panel pasivo, como en Far, y sigue al cursor; la misma tecla la oculta y la vista rápida (`Ctrl+Q`) la reemplaza. Con *Información de archivo en el panel pasivo* desactivado (**Configuración → Panel**) se abre en una ventana, que se cierra con la misma tecla, `Enter`, `Esc` o un clic fuera de ella.
* **Historial de Navegación:** Muestra una lista de directorios visitados recientemente. Seleccione una fila y presione `Enter` para saltar directamente a ella.
* **Lista de Favoritos (Hotlist):** Marcadores personalizados para añadir, eliminar y seleccionar sus carpetas más visitadas.

### 1.3 Pestañas de Carpetas
* **Pestañas por panel:** cada panel tiene su propia lista de pestañas; cada pestaña recuerda su carpeta (local, SFTP o dentro de un archivo comprimido), cursor, selección, modo de vista, orden, filtro y tamaños de carpetas. Las pestañas nuevas se abren junto a la actual en la misma carpeta (`Ctrl+Alt+T` en Norton, `Ctrl+T` en Estándar) o en la carpeta bajo el cursor (`Ctrl+Alt+O` en Norton, `Alt+O` en Estándar).
* **Barra de pestañas:** aparece sobre un panel con más de una pestaña (o siempre, ver **Opciones → Configuración → Panel**). Los títulos son el nombre de la carpeta (`servidor:carpeta` en paneles SFTP), acortados con `…` si falta espacio y numerados para `Alt+1` … `Alt+9`. Clic para cambiar, clic central para cerrar.
* **Carga en segundo plano:** una pestaña sigue cargando mientras mira otra; su listado llega a esa pestaña, nunca a la que está en pantalla.
* **Pestañas bloqueadas:** **Izquierda/Derecha → Pestañas → Bloquear pestaña** fija una pestaña a su carpeta; al entrar en otra carpeta desde ella se abre una pestaña nueva, y cerrarla (**Cerrar pestaña**, `Ctrl+Alt+W` en Norton, o un clic central sobre ella) pide confirmación. **Cambiar nombre** le da un título fijo.
* **Intercambiar paneles** (`Ctrl+U`) intercambia los paneles junto con sus pestañas.

### 1.4 Refresco automático
* Los paneles siguen los cambios hechos por otros programas: la carpeta de la pestaña activa de cada lado se observa (notificaciones nativas, no recursivas) y se relee en segundo plano, sin el título "Cargando…", manteniendo cursor y selección. También se actualizan las marcas de Git y los tamaños calculados de las carpetas que cambiaron.
* Las ráfagas se agrupan: un cuarto de segundo sin cambios, o como mucho unos dos segundos durante una copia larga, produce una sola relectura.
* Las unidades de red, las rutas de WSL y las carpetas que no se pueden observar se sondean (**Intervalo de sondeo en carpetas de red**). Las carpetas SFTP se sondean por la conexión solo con **Sondear también las carpetas de paneles SFTP** (cada 30 s por defecto); los paneles de archivos comprimidos y las carpetas que superan el límite de objetos de **Desact. actualización si los obj. superan** no se refrescan solos.
* Se desactiva en **Opciones → Configuración → Panel → Actualizar paneles automáticamente al cambiar las carpetas**.
* **Actualizar** (`Ctrl+R`; `Ctrl+L` en los presets Neovim y yazi) relee los dos paneles en el acto y además borra y vuelve a pintar toda la pantalla, así desaparece lo que haya dejado en ella un programa externo. **Releer panel** (menú Izquierda / Derecha) solo relee.

### 1.5 Ratón
Donde el terminal reporta el ratón (ver **Soporte de ratón** en los ajustes de Interfaz), todo lo que hace el teclado también está a un clic:
* **Paneles:** un clic activa el panel y mueve el cursor, doble clic abre. `Ctrl`+clic marca una entrada, `Shift`+clic marca desde el cursor hasta ella. El clic derecho marca (arrastrar con el botón derecho marca un rango), o abre el menú contextual si así lo indica **Clic derecho en un archivo**. Los títulos de columna ordenan (otro clic invierte). El título con la carpeta abre el historial de carpetas; con clic derecho, el selector de unidad. La rueda mueve el cursor del panel bajo el puntero.
* **Arrastrar y soltar:** arrastre archivos (los marcados, si toma una fila marcada) al otro panel, a una carpeta, a `..`, a una pestaña o a la línea de comandos. Una etiqueta junto al puntero dice qué va adónde; dejar el puntero en la primera o la última fila de un panel desplaza su lista. Soltar copia; mantenga `Shift` al soltar para mover. Se abre el diálogo habitual de Copiar / Mover (o la tarea arranca directo si su confirmación está desactivada), así que filtros, conflictos, la cola y SFTP funcionan como con `F5` / `F6`. Cualquier tecla cancela el arrastre. Los archivos soltados desde el explorador del sistema llegan al terminal como texto: sus rutas van a la línea de comandos.
* **Borde entre los paneles:** arrástrelo para darle más lugar a un panel; doble clic los vuelve a repartir por igual (también las acciones `panel_split_grow`, `panel_split_shrink` y `panel_split_reset`).
* **Barras:** los títulos del menú abren sus menús, los ítems se ejecutan, pasar el puntero mueve la selección y abre submenús. Con la barra de menú oculta, apuntar a la fila superior la muestra. La barra de teclas de función pulsa su tecla (con los modificadores que muestra), la línea de comandos toma el foco, la barra de transferencias abre el panel de transferencias y el aviso de actualización abre su diálogo. Pestañas: clic para cambiar, clic medio para cerrar.
* **Diálogos:** botones, listas, casillas, opciones, pestañas y campos de texto (el clic ubica el cursor) responden; doble clic en una fila de lista equivale a Enter y la rueda desplaza las listas. Arrastre un diálogo por su borde superior para moverlo (doble clic: vuelve al centro); los de contenido elástico (ayuda, listas, Git, panel de transferencias...) también se agrandan desde la esquina inferior derecha. Un clic afuera cierra menús, listas y ventanas informativas, nunca un diálogo donde estaba escribiendo o decidiendo algo.
* **Visor y editor:** la rueda desplaza (también sin barra de desplazamiento); en el editor el clic ubica el cursor y arrastrar selecciona (`Alt` + arrastre selecciona un bloque).

---

## 📂 2. Operaciones del Sistema de Archivos

Las operaciones de archivo en Pairee son asíncronas, procesándose en una cola en segundo plano (`tokio`) para asegurar que la interfaz del usuario permanezca completamente fluida.

### 2.1 Selección Múltiple y Marcado
* Marque archivos pulsando `Insert` o la barra `Espaciadora` sobre un archivo. El cursor se desplaza automáticamente hacia abajo. Sobre una carpeta, además mide su tamaño (ver **Tamaño de carpetas** más abajo).
* Utilice la tecla `+` (Teclado numérico) para marcar un grupo de archivos según un patrón de máscara (ej. `*.rs` o `temp_*`).
* Utilice la tecla `-` (Teclado numérico) para desmarcar archivos que coincidan con el patrón.
* Utilice la tecla `*` (Teclado numérico) para invertir la selección del panel activo.
* **Filtro del Panel:** Aplica un filtro comodín activo (ej. `*.rs`) para restringir los archivos visibles en el panel actual. Las carpetas siguen visibles para poder navegar, el filtro se mantiene en todas las carpetas que abra el panel (y en la sesión guardada) y el título del panel lo muestra, ej. `[filtro: *.rs]`. Aplique una máscara vacía para volver a ver todo.
* **Filtro rápido** (`Ctrl+Alt+F` en Norton, `f` en yazi, `Espacio /` en Neovim; también en el menú de usuario): escriba parte de un nombre y, mientras escribe, las entradas que lo contienen (sin distinguir mayúsculas) suben al principio y las demás siguen en la lista pero atenuadas, así no se oculta nada y el cursor llega a todos los archivos. El título del panel lo muestra, ej. `[rápido: rep]`. `Enter` lo mantiene mientras trabaja en la carpeta; `Esc` en su cuadro lo borra (también uno mantenido antes) y salir de la carpeta lo quita.

<!-- help:copy -->
### 2.2 Copiar y Mover/Renombrar
* **Procesamiento en Segundo Plano:** Las tareas de copia y movimiento se ejecutan de forma asíncrona, mostrando barras de progreso en tiempo real, bytes transferidos, nombres de archivos y porcentajes.
* **Resolución de Duplicados:** Si un archivo ya existe en el destino, decide la opción *Archivos ya existentes*: Preguntar, Sobrescribir, Omitir, Sobrescribir más antiguos o Renombrar. Con Preguntar, un diálogo ofrece `o` sobrescribir, `a` sobrescribir anteriores, `s` omitir y `r` renombrar copia (el archivo entrante recibe un nombre libre), en mayúscula para todos los archivos, y `x` para cancelar el trabajo. Cuando los dos archivos tienen los mismos datos (mismo tamaño y fecha de modificación, o el mismo hash con *Verificar* activado y archivos de hasta 64 MiB) el diálogo lo indica y ofrece `i` *Saltar idénticos*: este archivo y todos los idénticos siguientes se omiten sin preguntar, y por los demás se sigue preguntando.
* **Marcas:** Al terminar el trabajo, los elementos copiados o movidos dejan de estar marcados; los que fallaron o se omitieron siguen marcados, para poder intentarlo de nuevo.
* **Opciones para Enlaces Simbólicos:**
  - *Copiar enlace:* Copia la referencia del enlace simbólico.
  - *Copiar destino:* Resuelve el symlink y copia el contenido físico original.
  - *Omitir enlaces:* Deja fuera los enlaces.

<!-- help:multi-rename -->
### 2.2.1 Renombrado múltiple
Pulse `Ctrl+Shift+F6` (`Ctrl+Shift+M` en el preset Estándar; o **Archivos → Renombrado múltiple**) para renombrar de una vez todos los elementos seleccionados (o el que está bajo el cursor). El diálogo muestra una tabla de vista previa (nombre actual, nombre nuevo, estado) que se actualiza mientras escribe; no se renombra nada hasta pulsar **Renombrar**.
* **Máscaras de nombre y extensión:** `[N]` nombre sin extensión, `[N2-5]` caracteres 2 a 5, `[N3]` el 3.er carácter, `[N2-]` del 2.º al final, `[N2,3]` 3 caracteres desde el 2.º, `[E]` extensión (mismos rangos), `[P]` nombre de la carpeta, `[C]` contador, `[Y]` `[M]` `[D]` `[h]` `[m]` `[s]` fecha y hora de modificación. El resto del texto se copia tal cual; una máscara de extensión vacía elimina el punto.
* **Contador:** valor inicial, paso (puede ser negativo) y número mínimo de dígitos (relleno con ceros).
* **Buscar y reemplazar:** se aplica al nombre nuevo completo; texto literal por defecto o expresión regular (`$1`, `${nombre}` en el reemplazo) si se marca *Expresión regular*. *Ignorar mayúsculas* sirve para ambos.
* **Mayúsculas:** sin cambios, minúsculas, MAYÚSCULAS o Tipo Título, aplicado al final.
* **Detección de conflictos:** las filas con nombre vacío, caracteres que el sistema de archivos no admite (`<>:"/\|?*`, nombres reservados como `CON` en Windows), nombres duplicados o nombres de otros archivos de la carpeta se muestran en rojo y **Renombrar** queda desactivado hasta corregirlos.
* **Ejecución segura:** los renombrados se ordenan para no sobrescribir ningún archivo; los intercambios y ciclos (`a → b`, `b → a`) pasan por un nombre temporal. Si un renombrado falla, se deshacen los ya hechos. Funciona en paneles locales y SSH/SFTP.

<!-- help:delete -->
### 2.3 Borrado Seguro (Wipe) y Eliminación
* **Eliminación Normal:** Mueve archivos/carpetas a la papelera del sistema o los borra permanentemente según su configuración (*Enviar a la papelera de reciclaje* en Configuración › Sistema, activado por defecto). La confirmación dice cuál: *¿Mover … a la papelera?* o *¿Borrar definitivamente …? No se puede deshacer.*
* **Borrado Seguro (Wipe):** Sobrescribe varias veces el contenido del archivo con patrones fijos (0x00, 0xFF, 0x55 y ceros) antes de eliminarlo, lo que dificulta mucho su recuperación; en discos SSD no se puede garantizar.

### 2.4 Creación de Enlaces
* Crea fácilmente enlaces simbólicos o duros asociando un archivo o carpeta de origen con una ruta de destino específica.

### 2.4.0 Atributos de archivo
* **Atributos** (`Ctrl+A`) muestra el nombre, la ruta, el tamaño, el propietario, el grupo, el número de enlaces y las fechas de modificación, de último acceso y de creación del elemento bajo el cursor. Debajo están la marca de solo lectura y, donde existen permisos (Linux, macOS, SFTP), una cuadrícula de casillas: lectura, escritura y ejecución para el propietario, el grupo y los demás, y luego setuid, setgid y sticky. Las flechas se mueven entre la marca y las casillas, `Espacio` (o un clic) cambia la que está bajo el cursor y `r` siempre cambia la marca. El modo octal bajo la cuadrícula sigue a las casillas, y escribir un modo completo (`0`-`7`, tres o cuatro dígitos) también mueve las casillas. `Enter` guarda y `Esc` cierra sin cambios.

### 2.4.1 Deshacer y rehacer operaciones de archivos
`Alt+Retroceso` (`Ctrl+Z` en Estándar, `u` en Neovim; o **Archivos → Deshacer**) revierte la última operación de archivos y `Alt+Shift+Retroceso` o `Ctrl+Alt+Y` (`Ctrl+Y` en Estándar, `Ctrl+R` en Neovim; o **Archivos → Rehacer**) la repite. El menú muestra qué se va a revertir, por ejemplo *Deshacer: Mover (3 elementos)*. Pairee guarda en memoria las últimas 50 operaciones de la sesión.
* **Qué se puede deshacer:** renombrar y renombrado múltiple (también en paneles SSH/SFTP), mover (`F6`, en la misma unidad o en otra), copiar (se borran las copias nuevas; una copia que sobrescribió un archivo existente nunca se borra), crear carpeta, crear enlace y enviar a la papelera (los elementos se restauran desde la Papelera de reciclaje / papelera en Windows y Linux).
* **Qué no:** el borrado definitivo, la destrucción segura (wipe), copiar/mover/borrar en paneles SSH y enviar a la papelera en macOS. El diario las registra igualmente; al intentar deshacerlas se avisa y se quitan del historial.
* **Comprobaciones de seguridad:** antes de ejecutar nada, una confirmación enumera lo que se va a revertir. Cada elemento se comprueba antes: el archivo debe seguir existiendo con el mismo tamaño y fecha, y su ubicación original debe estar libre. Lo que cambió se muestra como omitido y no se toca; nunca se sobrescribe nada. Deshacer y rehacer usan los mismos caminos que la operación original (trabajos del Transfer Engine, el ejecutor de renombrados), así que el progreso, la cancelación y el registro del trabajo funcionan como siempre.

### 2.5 Operaciones con Privilegios Elevados (Administrador / Sudo)
* Cuando el sistema rechaza una operación (crear carpeta, renombrar, borrado permanente, copia o movimiento y, en Linux y macOS, los permisos que se cambian con `Ctrl+A`) por falta de permisos, Pairee le ofrece reintentarla con privilegios de administrador (`Enter`) o dejarla (`Esc`); con *Solicitar derechos de administrador: Para modificación* activado (Opciones → Sistema) la reintenta enseguida sin preguntar. Otros errores (un nombre que ya existe, un disco lleno...) sólo dicen qué falló. La ejecuta usando un ejecutable asistente de elevación (el propio Pairee, ejecutado con `sudo` en Linux y macOS o con una solicitud UAC en Windows) sin necesidad de reiniciar la aplicación; si `sudo` todavía recuerda su contraseña, no se pide nada y la pantalla no se interrumpe. Una copia o un movimiento reintenta sólo los archivos que el sistema rechazó, y sólo si puede leerlos; el error nombra la ruta que rechazó el archivo (el destino cuando no se pudo escribir allí).
* **Borrar lo que no tiene permiso para borrar:** un borrado que el sistema rechaza dice cuántos elementos quedaron, la primera ruta rechazada y el motivo (por ejemplo `Permission denied`). En un borrado permanente en el disco local, Pairee ofrece además borrar lo que quedó con privilegios de administrador (`Enter`) o dejarlo (`Esc`). Un elemento cuya carpeta no permite quitarlo (una carpeta de solo lectura, o que pertenece a root) se rechaza entero antes de tocar nada de su contenido, así nunca queda a medio vaciar. Enviar a la papelera no se puede elevar (iría a la papelera de root): el mensaje dice por qué falló, y un borrado permanente (`Shift+Delete` en la mayoría de los mapas de teclas) se puede reintentar como administrador.
* **Leer carpetas como administrador (Linux y macOS):** con *Solicitar derechos de administrador: Para lectura* activado (Opciones → Sistema), al entrar en una carpeta que no puede leer Pairee ofrece leerla con `sudo` (`Enter`; `Esc` lo deja donde estaba). `sudo` pide su contraseña en la terminal mientras Pairee se aparta, y Pairee vuelve con la pantalla redibujada entera. Las relecturas siguientes usan las credenciales que `sudo` recuerda por un tiempo (15 minutos de forma predeterminada) y nunca piden la contraseña por su cuenta: cuando vencen, una relectura automática conserva lo que muestra el panel, y entrar en la carpeta o `Ctrl+R` vuelven a preguntar. La carpeta la lista el propio Pairee ejecutado como root, así que sólo hace falta `sudo` (ni `python3` ni otras herramientas). Si `sudo` está configurado para pedir la contraseña cada vez (`timestamp_timeout = 0`), la lectura como administrador no puede funcionar: Pairee lo dice; use `sudo pairee` en su lugar.
* **Ver archivos como administrador (Linux y macOS):** con el mismo ajuste activado, `F3` sobre un archivo local que no puede leer (o dentro de una de esas carpetas) ofrece leerlo con `sudo` del mismo modo; el visor lo muestra en sólo lectura, con *Leído como administrador* en su línea de estado (de un archivo de más de 64 MiB se muestran los primeros 64 MiB). Mientras `sudo` recuerda la contraseña, el archivo se abre directamente. El editor no edita esos archivos.
* **Ejecutar Pairee con `sudo` (Linux y macOS):** `sudo pairee` trabaja con su propia configuración: root guarda la configuración, el log, la sesión y los datos de los plugins en su propio home (`/root/.config/FittyAr/Pairee`, etc. en Linux), digan lo que digan `HOME` y `XDG_*`, así `sudo -E` nunca deja archivos de root en las carpetas del usuario ni carga sus plugins. Como root los plugins siempre corren en Modo Seguro y la autoactualización se rechaza salvo que el programa pertenezca a root (actualice su copia sin sudo). El instalador de Linux deja disponible el comando `sudo pairee` (ver el README).

---

## 🔍 3. Búsqueda, Visor y Editor

<!-- help:search -->
### 3.1 Búsqueda Avanzada
* **Carpeta:** El diálogo empieza en la carpeta del panel activo; suba al campo *Buscar en carpeta* para buscar en otra (`~` es su carpeta personal y una ruta relativa se lee desde la carpeta del panel).
* **Filtros:** Busca archivos recursivamente con filtros por nombre (ej. `*.toml`, `src*`).
* **Búsqueda por Contenido:** Busca palabras o fragmentos de texto dentro de los archivos, en cualquier codificación.
* **Resultados:** Cada coincidencia se nombra por su ruta debajo de la carpeta buscada y, al buscar contenido, también muestra la primera línea que coincide con su número (*sub/notas.txt  2: la línea buscada*). El título indica qué se buscó.
* **Navegación de Resultados:** `Enter` cierra la búsqueda y salta al archivo en el panel activo. `F3` muestra y `F4` edita el archivo seleccionado; al cerrar el visor o el editor los resultados siguen ahí. `P` lista todos los resultados en el panel activo (*[resultados de búsqueda]* en su título), donde se pueden copiar, mover, borrar o ver como cualquier archivo; al salir de la carpeta la lista termina.

<!-- help:viewer -->
### 3.2 Visor Interno y Vista Rápida
* **Modos del Visor:** Alterna entre modo Texto normal y modo Hexadecimal.
* **Modo Hexadecimal:** Muestra offsets, valores hexadecimales y representación ASCII lado a lado. Excelente para inspeccionar archivos binarios.
* **Búsqueda en el Visor:** Presione `F7` dentro del visor para buscar cadenas de texto. `Enter` busca y cierra el diálogo, así se ve la coincidencia, o *No encontrado* en la línea de estado; `F3` va a la siguiente coincidencia y `Shift+F3` a la anterior (`n` / `N` en los presets Neovim y yazi), y `F3` antes de buscar abre el diálogo. La búsqueda recorre todo el archivo en segundo plano (progreso en la línea de estado, `Esc` la cancela). La línea de estado indica la línea del cursor (*Línea 12 de 3400*) y, en modo hexadecimal, los bytes en pantalla (*Posición 0x100–0x2FF de 4 KiB*); allí `Fin` muestra una última pantalla completa.
* **Resaltado de sintaxis:** Los archivos de código se colorean según el lenguaje en modo texto, como en el editor.
* **Archivos grandes:** Los archivos se leen por bloques con un índice de líneas construido en segundo plano, así que los de varios gigabytes se abren al instante con memoria acotada.
* **Codificaciones:** La codificación se detecta (marca de orden de bytes, UTF-16, UTF-8, páginas de códigos como Windows-1252 o Shift-JIS) y se muestra en la línea de estado; `F8` permite cambiarla a mano.
* **Vista Rápida:** Muestra una vista previa del archivo seleccionado en el panel opuesto. Admite vistas de texto (primeros 256 KiB, en la codificación detectada) y listado de metadatos de archivos comprimidos.

<!-- help:editor -->
### 3.3 Editor integrado
* Toda la edición se hace en el editor integrado (`F4`); Pairee nunca lanza un editor externo.
* Deshacer/rehacer (`Ctrl+Z` / `Ctrl+Y`), guardar y guardar como (`Shift+F2`).
* **Buscar y reemplazar** (`F7` / `Ctrl+F`, `Ctrl+F7` / `Ctrl+H`): distinguir mayúsculas, palabras completas, expresiones regulares (con grupos `$1` en el reemplazo), búsqueda hacia atrás y continuar desde el otro extremo. `F3` / `Shift+F7` buscan la siguiente coincidencia y `Alt+F7` / `Shift+F3` la anterior; **Reemplazar** avanza coincidencia por coincidencia y **Todos** reemplaza todas en un solo paso de deshacer. Las coincidencias visibles se resaltan, y los patrones anteriores vuelven con `Ctrl+Arriba` / `Ctrl+Abajo`.
* **Resaltado de sintaxis** para los lenguajes de las gramáticas predeterminadas de Sublime Text (Rust, C/C++, Python, JavaScript, HTML, Markdown, JSON, YAML, shell y muchos más), con los colores del tema. Solo se procesan las líneas en pantalla, así que los archivos grandes siguen siendo rápidos; se puede desactivar, y los archivos que superan un tamaño se abren sin él.
* Selección con `Shift` + teclas de movimiento o con el ratón, selección vertical por bloques con `Alt+Shift` + flechas (o el modo bloque `Ctrl+B` y `Shift` + flechas, para Windows Terminal), y copiar / cortar / pegar (`Ctrl+C` / `Ctrl+X` / `Ctrl+V`) con el portapapeles del sistema, o uno interno cuando no hay ninguno disponible.
* Conserva los finales de línea (LF/CRLF), el salto de línea final y la marca de orden de bytes (BOM); respeta el tamaño de tabulación, la expansión de tabulaciones, el auto-sangrado y los números de línea.
* Los archivos en otras codificaciones (Windows-1252, ISO-8859-x, Shift-JIS, UTF-16...) se editan en la codificación que detecta el visor, que la línea de estado indica, y se guardan en ella. Sólo se rechaza un archivo binario o uno que su codificación no volvería a guardar byte a byte; un carácter que la codificación no puede guardar no se guarda (el error lo nombra) en lugar de escribirse como otra cosa.
* Avisa o bloquea los archivos de solo lectura y pregunta antes de sobrescribir un archivo modificado por otro programa.
* Al salir del editor con cambios sin guardar pregunta qué hacer: `Enter` (o `G`) guarda y cierra, `D` descarta los cambios, `Esc` vuelve al editor.

---

<!-- help:screens -->
## 🛠️ 4. Multitarea y Gestión de Pantallas (Screens)

Pairee cuenta con una arquitectura de entornos de trabajo concurrentes (por ejemplo, puede editar un archivo, ver otro, ejecutar comandos en terminal y explorar los paneles de archivos simultáneamente).

* **Menú de Pantallas:** Muestra la lista de todas las pantallas activas. El entorno actual se marca con un asterisco (`*`).
* **Preservación de Estado (Suspend/Resume):** Cambiar de pantalla mantiene el estado de los diálogos emergentes activos. Por ejemplo, si está a medio camino en un prompt de copia de archivos, puede ir a la lista de pantallas, consultar un archivo en el Editor y regresar reanudando la ventana de copia exactamente donde estaba.
* **Atajos de Navegación:** Utilice los atajos de teclado para avanzar o retroceder en el carrusel de pantallas abiertas sin necesidad de desplegar el menú.
* **Pantallas de Terminal:** Un comando escrito en la línea de comandos se ejecuta en su propia pantalla de terminal dentro del layout de Pairee (el menú y las barras de pantallas y de teclas F siguen visibles): en local, o en el servidor de un panel SSH. La pantalla es una terminal emulada, así que los programas interactivos (`vim`, `top`, un shell de `sudo su`) funcionan ahí. Lo que escribe va al programa en ejecución; `Alt+O` vuelve a los paneles mientras sigue ejecutándose (`Ctrl+Tab` o la lista de pantallas, `F12`, regresan a ella), `F8` lo detiene, `F10` (o la casilla `[×]`, o `Supr` en la lista de pantallas) cierra la pantalla, y `Shift+Arriba/Abajo`, `Shift+RePág/AvPág` o la rueda del ratón recorren su salida. El borde inferior indica qué hace cada tecla, y el título cómo terminó el programa: *terminado*, *falló, código 2* (su código de salida), *terminado por la señal 9* o *interrumpido* si usted lo detuvo; la lista de pantallas dice lo mismo. Cuando el programa termina, `Enter` o `Esc` cierran la pantalla y los paneles se vuelven a leer. Un `&` final se acepta y funciona igual. Las líneas que guarda cada pantalla se configuran en Opciones → Sistema.

### 4.1 Línea de Comandos

* **`cd`** entiende nombres entre comillas (`cd "Mis Documentos"`, como los inserta el arrastrar y soltar), `~` y `~/carpeta`, `cd -` (vuelve a la carpeta anterior), rutas relativas, y funciona dentro de paneles SFTP y de archivos comprimidos. Cada `cd` se agrega al historial de carpetas.
* **`z <palabras>`** salta a la carpeta visitada más frecuente que coincide con las palabras (vea *Ir a una carpeta frecuente*); `z` solo abre la lista.
* **Edición:** `Izquierda`/`Derecha`, `Inicio`/`Fin`, `Retroceso`/`Supr` y `Ctrl+W` (borra la palabra anterior) editan la línea; un prompt largo se desplaza para que lo que escribe siga visible.
* **Autocompletado:** `Tab` completa el nombre de archivo o carpeta antes del cursor; púlselo otra vez para la siguiente coincidencia.

---

<!-- help:tools -->
## 🧰 5. Utilidades y Herramientas Avanzadas

* **Menú de Acciones Contextuales:** Abre un diálogo contextual con opciones rápidas (Ver, Editar, Copiar, Mover, Eliminar, Comprimir, Extraer) relativas al archivo seleccionado. Detecta archivos comprimidos (ZIP, 7z, RAR, ISO, TAR, GZ, BZ2, XZ...) y añade opciones dinámicas de archivo; **Extraer** (`Shift+F2`) pregunta en qué carpeta desempaquetar los archivos comprimidos seleccionados y propone la del otro panel (o la de los propios archivos, con una nota que dice por qué, cuando el otro panel muestra un archivo comprimido o una carpeta remota; una ruta relativa se toma desde la carpeta de los archivos), y **Probar integridad** descomprime cada entrada para comprobarla.
* **Comprimir (`Shift+F1`):** empaqueta los archivos y carpetas seleccionados en un archivo comprimido nuevo en la carpeta del otro panel (junto a los archivos cuando ese panel muestra un archivo comprimido o una carpeta remota). El diálogo pide el nombre, el formato (`.zip`, `.tar.gz`, `.tar.zst` o `.7z`, que se cambia con `←`/`→` o `Espacio`; un nombre escrito con una de esas extensiones elige ese formato), el nivel (rápido, normal o máximo) y, para zip y 7z, una contraseña opcional: el archivo se cifra con AES-256 (7z cifra también los nombres). La contraseña se muestra oculta y no se guarda en ningún lado. Un archivo comprimido que ya existe nunca se reemplaza.
* **Archivos comprimidos como carpetas:** `Enter` (o `Ctrl+Av Pág`) sobre un zip, tar, tar.gz/tgz, tar.bz2/tbz2, tar.xz/txz, tar.zst/tzst o 7z lo abre en el panel como una carpeta; con 7-Zip instalado (en el `PATH` o en su carpeta habitual) también los RAR, ISO, CAB, WIM, ARJ, LZH, CPIO, RPM, DEB, XAR, DMG, VHD/VHDX, SquashFS, CHM, los archivos divididos `.001` y los archivos comprimidos sueltos (`.gz`, `.bz2`, `.xz`, `.zst`, `.lzma`), de solo lectura, además de los 7z con códecs que el lector incorporado no tiene (Deflate64...). El 7-Zip reducido que Pairee descarga en Windows sólo lee CAB de entre ellos; el título muestra la ruta interna (`archivo.zip/carpeta/interna`), las subcarpetas se abren con `Enter` y `..` en la raíz del archivo vuelve a la carpeta que lo contiene, con el cursor sobre él. `F3` y la Vista rápida muestran las entradas (leídas en memoria, hasta 64 MiB). `F5` copia la selección al otro panel mediante el Transfer Engine, con el mismo extractor seguro que **Extraer** (sin rutas fuera del destino, sin escribir a través de enlaces y con límites de tamaño); los archivos que ya existen siguen la opción de conflictos (sobrescribir, sobrescribir más antiguos, omitir, renombrar o preguntar), igual que **Extraer**. Los zip, tar (simples, .gz, .bz2, .xz, .zst) y 7z también se pueden modificar: `F5` desde otro panel copia archivos y carpetas dentro del archivo comprimido (con sus permisos y fechas) (una entrada que ya existe sigue la opción de conflictos del diálogo de copia: sobrescribir, sobrescribir más antiguos, omitir, renombrar o preguntar), `F4` edita una entrada mediante una copia local que se escribe de vuelta al guardar, `F7` crea una carpeta y `F8` borra entradas y `F6` mueve entradas fuera del archivo comprimido o archivos hacia él (el archivo se reescribe en un temporal que luego reemplaza al original, con sus mismos permisos; un movimiento quita solo lo que se copió, así que una entrada omitida porque ya había un archivo en el destino sigue en el archivo comprimido). Las acciones que un archivo comprimido no admite (renombrar, atributos...) muestran un aviso. Las copias hacia o desde un archivo comprimido y los borrados dentro de él quedan en el diario de deshacer como no reversibles. Un archivo comprimido guardado dentro de otro también se abre con `Enter`: se extrae a un archivo temporal privado la primera vez que se lista (hasta 512 MiB) y allí es de solo lectura (funcionan el visor y la Vista rápida; para extraer de él, cópielo antes fuera del archivo exterior); `..` en su raíz vuelve al archivo que lo contiene. Los archivos comprimidos de paneles SSH no se abren como carpetas.
* **Comparar Carpetas:** (**Comandos → Comparar carpetas**) Compara de forma recursiva y en segundo plano (`Esc` cancela) las carpetas de ambos paneles para resaltar y marcar automáticamente los archivos diferentes; una carpeta presente en ambos lados figura como distinta cuando algo en su interior difiere. Las fechas de modificación que difieren como mucho `compare_mtime_tolerance_secs` (2 s por defecto, la granularidad de FAT) cuentan como iguales; en Windows y macOS los nombres se emparejan sin distinguir mayúsculas. Cada lado puede ser una carpeta local, una carpeta SFTP o una carpeta dentro de un archivo comprimido. La lista de resultados se recorre con las flechas, `RePág` / `AvPág`, `Inicio` / `Fin` y la rueda del ratón. Las diferencias se marcan en ambos paneles: a la izquierda lo que solo existe allí o difiere, a la derecha lo que solo existe allí o difiere (*Comparar carpetas marca ambos paneles* en **Configuración → Panel**; desactivado, solo se marca el panel izquierdo).
* **Sincronizar Carpetas:** (**Comandos → Sincronizar carpetas**) Sincronización de directorios entre ambos paneles:
  1. *Opciones:* sentido (`Espacio` o `→` lo cambian, `←` vuelve atrás) — **Izquierda → Derecha** (copia a la derecha lo nuevo y lo modificado; por defecto no sobrescribe un archivo más nuevo de la derecha), **Derecha → Izquierda**, **Ambos sentidos** (gana el archivo más nuevo; los conflictos con la misma fecha se omiten) o **Espejo Izquierda → Derecha** (además borra lo que solo existe a la derecha); comparar el contenido con el algoritmo de hash de las transferencias (dos archivos del mismo tamaño solo son iguales si su contenido coincide); ignorar archivos ocultos; y una máscara de filtro con la sintaxis del filtro de copia (`*.rs;*.toml` incluye, `!target` excluye, separados por `;`). `Enter` en cualquiera de ellas compara. Intercambie los paneles (`Ctrl+U`) para hacer el espejo en el otro sentido.
  2. *Revisión:* tras la comparación (en segundo plano, `Esc` cancela) se lista cada diferencia con su estado, tamaño y acción prevista, además de los totales de archivos y bytes a copiar o borrar. Teclas: `→`/`>` copiar a la derecha, `←`/`<` copiar a la izquierda, `Supr`/`D` borrar (elementos de un solo lado), `S` omitir, `Espacio` alterna entre las acciones permitidas, `Tab` cambia el sentido (restableciendo las acciones por defecto), `E` muestra u oculta los archivos iguales, `Enter` aplica, `Esc` vuelve a las opciones.
  3. *Aplicar:* los planes que borran algo piden una confirmación explícita (`S`/`Y`/`Enter`, `N`/`Esc`). Las copias y borrados se ejecutan como trabajos normales del motor de transferencias (progreso, pausa, cancelación y registro en el panel de transferencias); las copias sobrescriben el destino y conservan la fecha de modificación del origen, y los borrados siguen el ajuste "borrar a la papelera". Se pueden sincronizar carpetas locales y carpetas dentro de archivos comprimidos (los zip, tar y 7z admiten copias y borrados); los paneles SFTP no.
* **Tamaño de carpetas:** `Espacio` o `F3` sobre una carpeta, o `Ctrl+Alt+S` (`Alt+S` en Estándar) / **Comandos → Medir carpetas** (las carpetas marcadas, o todas si no hay ninguna marcada), calcula el tamaño total en segundo plano; marcar una carpeta (`Insert`, un clic) también la mide. La columna de tamaño lo muestra (una carpeta sin un solo byte conserva `<DIR>` en lugar de "0 B") hasta que cambie de carpeta; al releer la carpeta (`Ctrl+R`, tras una operación o un refresco automático) se vuelven a medir las carpetas cuya fecha de modificación cambió. `Esc` detiene el cálculo. No se siguen los enlaces simbólicos, los enlaces duros se cuentan una sola vez (Linux/macOS) y las carpetas que no se pudieron leer por completo se marcan con `+`. Funciona en paneles locales y SFTP.
* **Vista de uso de disco:** `Ctrl+Alt+D` (`Alt+D` en Estándar) / **Comandos → Uso de disco** analiza la carpeta actual (cancelable con `Esc`, con progreso en vivo) y lista su contenido de mayor a menor con porcentaje y barra. `Enter`/`→` abre una subcarpeta, `←`/`Retroceso` vuelve, `Supr`/`F8` elimina el elemento resaltado con la confirmación de borrado habitual (el elemento sale de la lista al terminar el borrado, también en paneles SFTP, sin volver a analizar) y `r`/`F5` vuelve a analizar. El resultado queda en caché: reabrir la vista sobre la misma carpeta es instantáneo.
* **Vista de rama:** `Ctrl+Alt+X` (`Ctrl+Mayús+B` en el preset Estándar, como en Total Commander) / **Comandos → Vista de rama** lista todos los archivos debajo de la carpeta actual en una sola lista plana, cada uno con su ruta relativa a la carpeta (el título muestra `[rama]` y cuenta los archivos mientras se leen en segundo plano). Ordenar, filtros, búsqueda rápida, selección, ver, editar, copiar (los archivos llegan planos al destino), mover, renombrar (en su propia carpeta) y eliminar funcionan como siempre. Los enlaces se listan pero no se recorren; las carpetas ocultas se recorren solo mientras se muestran los archivos ocultos. La acción otra vez, o salir de la carpeta, vuelve al listado normal. Funciona en paneles locales, SFTP y de archivos comprimidos. Se conserva en la sesión guardada y se actualiza sola cuando cambian archivos en cualquier subcarpeta (con la actualización automática activa).
* **Ir a una carpeta frecuente:** `Ctrl+Alt+Z` (`z` en el preset yazi) / **Comandos → Ir a carpeta frecuente** lista las carpetas visitadas, primero las más frecuentes y recientes (frecencia, como las ordena zoxide); al escribir se filtran de forma aproximada y `Enter` va a la carpeta. En la línea de comandos, `z <palabras>` salta directamente a la mejor carpeta que coincide con todas las palabras (la última debería coincidir con el nombre de la carpeta), y `z` solo abre la lista. Las carpetas que ya no existen en un disco local se quitan de la lista y se olvidan (las de recursos de red se conservan sin comprobar). La clasificación se guarda en `frecency.toml` junto a la configuración (como mucho 500 carpetas, con escritura atómica) solo mientras "Guardar historial de carpetas" está activado.
* **Comparar archivos:** `Ctrl+Alt+C` / **Comandos → Comparar archivos** compara los dos archivos seleccionados en el panel, o el archivo bajo el cursor de cada panel, fuera de Git. Los archivos de texto (en cualquier codificación que detecte el visor) muestran las diferencias por líneas, unificadas o lado a lado con números de línea (`Tab` cambia); los binarios y los muy grandes muestran si son idénticos, con sus tamaños y hashes BLAKE3. La vista de diferencias de Git usa el mismo visor.
* **Buscar duplicados:** `Ctrl+Alt+U` / **Comandos → Buscar duplicados** busca en la selección (o en la carpeta actual) archivos con el mismo contenido: elija el tamaño mínimo (en bytes o con unidad: `4 KiB`, `10 MB`), el algoritmo de hash, si se omiten las carpetas de control de versiones (`.git`, `.hg`, `.svn`: activado por omisión, porque sus archivos se parecen y borrar uno rompe el repositorio; una carpeta que usted seleccionó se busca siempre) y si se siguen los enlaces simbólicos (desactivado por omisión; si se activa, un archivo alcanzado por un enlace y por su propia ruta cuenta una vez y los enlaces que vuelven atrás se omiten); los enlaces duros cuentan una vez. La búsqueda corre en segundo plano con su progreso; los resultados se agrupan con el tamaño de cada grupo y el espacio desperdiciado, y cada archivo se nombra por su ruta debajo de la carpeta del panel. `Espacio` marca un archivo, `n` / `o` / `f` marcan todas las copias menos la más nueva / más antigua / primera de cada grupo, `u` desmarca todo, `Supr`/`F8` elimina los marcados y `t` los envía a la papelera (con la confirmación habitual; los archivos eliminados salen de la lista), `Enter` muestra el archivo en el panel.
* **Administrador de Procesos:** Muestra la lista de procesos activos con sus PIDs, nombres y uso de memoria, que se vuelve a leer cada dos segundos mientras está abierta (el filtro y el cursor se mantienen). `Supr` o `k` termina el proceso y `r` lo reinicia; ambos preguntan antes: `Enter` le pide que termine (SIGTERM), `F` lo fuerza (SIGKILL) y `Esc` cancela. `/` filtra la lista.
* **Árbol de carpetas:** `Alt+F10` (y `F10` en el diálogo Copiar / Mover) muestra las carpetas bajo la actual (o el destino), tres niveles de profundidad; los archivos no se listan. `Enter` va a la carpeta bajo el cursor (o la hace destino); `Retroceso` o `Enter` sobre `..` muestran el árbol de la carpeta de arriba, hasta la raíz.
* **Descripciones de Archivos:** Visualiza y edita descripciones con `Ctrl+Z` sobre cualquier archivo en el preset Norton (y en Neovim y yazi, que lo heredan; en el preset Standard la acción "Describir archivo" no tiene tecla hasta que le asigne una en la lista de atajos), guardándolas en archivos ocultos `Descript.ion`.
* **Asociaciones de Archivos:** Mapea extensiones de archivos a comandos de ejecución personalizados.
* **Menú de Comandos del Usuario:** Define accesos directos para ejecutar scripts o comandos personalizados sobre los archivos seleccionados. La ventana emergente se abre con `F2` (en el preset Estándar, desde **Comandos → Menú de usuario**) e incluye un conjunto predeterminado de accesos directos (Actualizar, Mostrar/ocultar archivos ocultos, Intercambiar paneles, Lista de tareas, Panel de Git, **Crear carpeta**, nueva pestaña, abrir en una pestaña nueva, cerrar pestaña, Filtro rápido, Ayuda, Editar).
* **Menú de Selección de Unidad:** (`Alt+F1` / `Alt+F2` en el preset Norton, o **Comandos → Dispos. Hotplug**) Muestra las unidades para cambiar de panel rápidamente: las letras de unidad en Windows; en Linux las carpetas principales más los discos montados bajo `/media`, `/run/media` y `/mnt` (memorias USB, discos adicionales) y los recursos de red montados (NFS, SMB, SSHFS); en macOS también los volúmenes de `/Volumes`. La lista se vuelve a leer cada dos segundos mientras está abierta, así aparece una unidad que se conecta o se monta entretanto. Junto a cada unidad figuran su sistema de archivos, el espacio libre y el tamaño (y su nombre, en Windows); una unidad que no responde enseguida (un recurso de red que dejó de contestar) aparece sin esos datos en lugar de demorar la lista.
* **Lista de tareas:** (`Ctrl+W`) Los procesos en ejecución con su PID, nombre, uso de procesador (Linux: la parte de un procesador usada en los dos últimos segundos, así que un proceso ocupado en varios núcleos pasa de 100) y memoria. La lista se vuelve a leer cada dos segundos. `s` cambia la columna por la que se ordena (PID y nombre de menor a mayor, procesador y memoria de mayor a menor; la columna lleva ▲ o ▼), `h` muestra u oculta los hilos propios del kernel (ocultos al principio, atenuados al mostrarlos), `/` filtra por nombre, `Supr` o `k` terminan el proceso y `r` lo reinicia (lo termina y vuelve a lanzar la misma línea de comandos); ambos preguntan antes.

---

## 🌐 6. Sistema Inteligente de Actualización Automática

Pairee incorpora un sistema de actualización inteligente integrado que identifica cómo se instaló la aplicación y gestiona las nuevas versiones de forma segura y automatizada.

### 6.1 Notificación Interactiva y Ventana Emergente de Versiones
* **Verificación Automática:** Si está habilitada, Pairee realiza una comprobación de la última versión en GitHub Releases de manera asíncrona al arrancar.
* **Indicador de Actualización:** Si existe una nueva versión disponible, se dibuja una etiqueta amarilla `▲ UPDATE` sobre la última casilla (`F12`) de la barra de teclas de función, abajo.
* **Visor del Registro de Cambios:** Al hacer clic en el indicador o seleccionar `Buscar actualizaciones` en el menú `F9 (Opciones)`, se abre la ventana de Actualización. Este diálogo obtiene y formatea las notas de versión (changelog) directamente desde GitHub y detalla el tamaño de la descarga.

### 6.2 Comportamiento según el Método de Instalación
Pairee analiza 13 métodos de instalación diferentes para aplicar la actualización de forma correcta:
* **Binarios Directos:**
  - **Linux / macOS (tar.gz):** Descarga el binario y realiza un reemplazo atómico en la ruta actual de ejecución. Solicita reiniciar para aplicar. Ejecutado como root (`sudo pairee`), Pairee solo reemplaza un programa que pertenezca a root, como la copia que el instalador de Linux deja para `sudo`; la copia propia del usuario se actualiza sin sudo, para que sus archivos sigan siendo suyos.
  - **Windows (ZIP):** Descarga la actualización y reemplaza el ejecutable en el sitio: Windows no permite sobrescribir un programa en ejecución, pero sí renombrarlo; así, el `pairee.exe` en ejecución se renombra aparte, el nuevo toma su nombre (si falla se restaura el anterior) y el sobrante se elimina en un inicio posterior. Solicita reiniciar.
  - **Windows (Inno Setup):** Descarga el archivo ejecutable del instalador y lo lanza de forma silenciosa en segundo plano (`/VERYSILENT`).
* **Gestores de Paquetes:** Si detecta que Pairee fue instalado mediante un gestor de paquetes (como `apt`, `dnf`/`rpm`, `pacman`, `nix`, `snap`, `flatpak` en Linux, o `winget`, `scoop`, `chocolatey` o Microsoft Store en Windows), la ventana mostrará el comando exacto de terminal necesario para actualizar (ej. `winget upgrade FittyAr.Pairee` o `sudo apt-get install --only-upgrade pairee`) para que pueda ejecutarlo usted mismo en la consola.

### 6.3 Verificación de Firma Segura
Para evitar la ejecución de binarios corruptos o comprometidos, el descargador de Pairee obtiene el asset de la release en memoria y lo comprueba dos veces antes de instalar nada a partir de ese mismo búfer: el hash SHA-256 contra el archivo `.sha256` de la release, y la firma minisign (archivo `.minisig`) contra la clave de release de Pairee fijada en el binario, cuyo comentario firmado debe nombrar ese mismo archivo. Ambas comprobaciones son obligatorias: si falta alguno de los archivos o no coincide, la actualización se rechaza.

---

## 🧩 7. Sistema de Complementos y Herramientas de Desarrollador

Pairee soporta un sistema de complementos basado en Lua que permite extender el gestor de archivos con comandos personalizados, visores de archivos y hooks de ciclo de vida.

### 7.1 Gestor de Complementos

Acceda al Gestor de Complementos desde **Barra de menú → Archivos → Comandos plugin**. Su tecla es `F11` (el preset Estándar no le asigna ninguna). Tiene tres pestañas:

- **Instalados:** Lista todos los complementos instalados con versión, insignia de confianza e indicadores de actualización disponible. Use `Enter` (o `c`) para editar sus ajustes, `t` para darle confianza, `e` para activarlo o desactivarlo, `p` para anclarlo y `D` para desinstalarlo.
- **Registro:** Busca el registro online de complementos e instala en segundo plano.
- **Herramientas de Desarrollador:** Disponible cuando `plugins_developer_mode = true` en los ajustes. Ofrece el asistente de inicialización, lint, empaquetado y envío.

### 7.2 Inicializar un Nuevo Complemento

En la pestaña **Herramientas de Desarrollador**, seleccione **Inicializar Nuevo Complemento** y siga el asistente paso a paso:
1. Ingrese el **nombre** del complemento (usado como nombre de carpeta e identificador en el manifiesto).
2. Ingrese una **descripción** breve.
3. Ingrese el nombre del **autor**.

Pairee clona los archivos de código base desde la rama interna `plugin-template`:

```
mi-complemento.pairee/
├── manifest.toml     ← nombre, descripción y autor pre-completados
├── main.lua          ← punto de entrada Lua listo para ejecutar
├── lang/en.toml      ← claves de traducción en inglés por defecto
├── help/en.md        ← documentación de ayuda para el usuario
├── icon.png          ← icono de marcador de posición 256×256
└── screenshots/
    └── screenshot1.png
```

### 7.3 La Rama `plugin-template`

El contenido de los archivos anteriores proviene de una **rama git huérfana dedicada** (`plugin-template`) en el repositorio de Pairee — nunca se muestra en ningún listado de plugins. Pairee localiza el repositorio local automáticamente recorriendo hacia arriba desde la ruta del binario. También puede configurar `PAIREE_REPO_DIR=/ruta/a/pairee` como variable de entorno para sobrescribir esto.

Si el repositorio no está disponible (ej. instalado como binario independiente), la rama de la plantilla se clona desde GitHub, para lo que hace falta conexión a Internet.

### 7.4 Comandos de Herramientas de Desarrollador

| Acción | Descripción |
|--------|-------------|
| **Init** | Crear un nuevo complemento desde la plantilla |
| **Lint** | Verificar el plugin en desarrollo activo: manifiesto, llamadas Lua no seguras y conflictos de teclas con los presets |
| **Package** | Escanear archivos, generar hashes SHA-256 y generar entrada de registro |
| **Submit** | Empaquetar el plugin, hacer el commit y abrir una Pull Request contra `plugin-registry` desde una rama nueva `plugin/<nombre>-<versión>`: en `FittyAr/Pairee` si su cuenta tiene permiso de escritura, si no en su fork (creado automáticamente). Nunca sube a `plugin-registry`, `master` ni `main`. Sin token de GitHub muestra los comandos para hacerlo a mano |

> **Consejo:** Edite la plantilla para futuros complementos haciendo checkout de la rama `plugin-template`, modificando los archivos y realizando un commit. Los nuevos complementos creados a partir de ese momento usarán su código base actualizado.

---

## 📖 8. Manuales de Integración Avanzada

Para módulos más complejos y detallados, por favor consulte sus manuales específicos:
* **Conexiones remotas (SFTP, FTP, FTPS, WebDAV, S3):** Consulte el [Manual de Conexiones Remotas](ssh_sftp.md).
* **Integración con Git:** Consulte el [Manual de Integración con Git](git_integration.md).
* **Detalle de Ajustes de Configuración:** Consulte el [Manual de Ajustes de Configuración](configuration_details.md).
* **Atajos de Teclado del Sistema:** Consulte la [Guía de Atajos de Teclado](keyboard_shortcuts.md).
* **Guía para Desarrolladores de Complementos:** Consulte la [Guía para Desarrolladores de Complementos](../../docs/plugin-dev-guide-es.md) y la [API Lua v1](../../docs/api/lua/v1.md).


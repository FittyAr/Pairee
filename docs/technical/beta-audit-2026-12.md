# Auditoría beta tester — Pairee v0.15.0

> **Fecha:** 2026-12-19 · **Commit base:** `6dbc939` · **Alcance:** la aplicación en uso real: todos los menús, teclas F, diálogos, visor, editor, Motor de transferencia, búsqueda, comparar y sincronizar carpetas, Git, terminal, plugins, conexiones, configuración, ayuda, en inglés y en español.

## Cómo se probó

* Pairee corrió en un Xwayland aparte (`:42`, 1500×950) en el escritorio virtual **IA** de KDE, dentro de alacritty, con la configuración en una carpeta aislada (nunca la de `~/.config/FittyAr/Pairee`).
* Las teclas se inyectaron por un proxy de pty (alacritty ignora los modificadores de XTEST), así que se probaron combinaciones reales con Ctrl, Alt y Shift en los cuatro presets.
* Árbol de prueba con 40 archivos numerados, un binario de 5 MB, JSON, Markdown, Rust, una imagen PNG, enlaces válidos y rotos, ZIP y tar.gz, un nombre de 120 caracteres, un repositorio Git con dos commits, carpetas con espacios y con «ñ», una carpeta vacía y archivos ocultos.
* Cada fallo se reprodujo, se corrigió y, donde fue posible, quedó una prueba de regresión (`src/smoke_tests/beta_audit.rs` y pruebas junto al código).

## Estado al cerrar

|Indicador|Valor|
|-|-|
|`cargo test`|✅ 2395 unitarias + integración, 0 fallos|
|`cargo clippy --all-targets -- -D warnings`|✅ limpio|
|`scripts/check_translations.py`|✅ 2023 claves en `en` y `es`|
|Fallos encontrados|43|
|Fallos corregidos|42 (B36 a medias: ver la pregunta M19)|

## Parte 1 — Fallos encontrados y corregidos

Solo informativo: ya están resueltos en este commit.

|ID|Área|Fallo|Corrección|
|-|-|-|-|
|B42|Paneles ocultos (Ctrl+O)|**Grave.** El área principal medía 0 filas: la línea de comandos y la barra F quedaban arriba, y la salida de un comando, el visor y el editor se dibujaban en 0 filas (invisibles).|El área principal ocupa el resto de la pantalla; la línea de comandos y la barra F quedan abajo. Prueba `hidden_panels_keep_room_for_the_viewer`.|
|B04|Menús|Atajos fijos de respaldo que mentían cuando la acción no tenía tecla en el preset (Estándar: «Mostrar nombres largos Ctrl+N» creaba una carpeta, «Menú de usuario F2» renombraba; «Releer Ctrl+R» en todos).|Cada entrada muestra solo la tecla que el mapa activo asigna a su acción. Prueba `every_menu_shortcut_runs_its_own_action` (los cuatro presets, todos los menús).|
|B05|Menús|Con un submenú abierto, Flecha derecha no hacía nada (desde «Izquierda» quedaba atascado).|Pasa al menú siguiente. Prueba `right_in_a_submenu_moves_to_the_next_menu`.|
|B03|Barra de menú|Al abrir F9 quedaba un trozo del título del panel («N▲] ─») junto al reloj.|La fila del menú se limpia antes de dibujarse.|
|B01|Primer inicio|Las descripciones de los presets se envolvían sin sangría.|Descripción con sangría propia.|
|B02|Búsqueda rápida|Diálogo de 9 filas tapando el panel y «Name starts with:re» sin espacio.|Diálogo de 3 filas; «El nombre empieza por: re».|
|B06|Ayuda|Tablas Markdown en crudo (`\| :--- \|`), código con comillas invertidas y espacios, dos líneas en blanco seguidas.|Tablas con columnas alineadas y cabecera, código solo por color, una línea en blanco entre bloques. Pruebas en `help/markdown.rs`.|
|B07|Ayuda|La lista lateral cortaba títulos («Keys: Vi layer (Neovim and yaz»).|La lista toma el ancho de su título más largo (entre 25 % y 40 %).|
|B08|Visor|La línea del cursor conservaba los colores de sintaxis: texto azul sobre la barra azul, invisible. La coincidencia buscada no se veía al cerrar el diálogo.|La fila resaltada usa los colores de selección; las coincidencias de la última búsqueda quedan marcadas.|
|B09|Visor|Buscar llevaba la coincidencia a la primera fila aunque ya estuviera a la vista (un archivo de 3 líneas perdía las primeras).|Si la coincidencia está en pantalla solo se mueve el cursor; la búsqueda parte del cursor. Prueba `a_visible_search_hit_does_not_scroll_and_f4_names_the_other_mode`.|
|B10|Visor|En modo hex, F4 seguía diciendo «Hex».|Dice «Texto».|
|B11|Visor de imágenes|El pie decía «UTF-8» y no daba dimensiones; F4/F7/F8 aparecían sin efecto.|Pie con «640 × 480 px · PNG»; se ocultan las teclas de texto.|
|B12|Barra F|«Discar» en inglés.|«Discard».|
|B13|Paneles|En la vista Completo los nombres largos se cortaban sin indicador.|Todos los nombres cortados terminan en `…` (ancho real de la columna).|
|B41|Paneles estrechos|A ~60 columnas la vista Completo recortaba columnas: tamaño «4.8» sin unidad, fecha «19/12/202», cabeceras «Tama».|Las columnas que no caben se ocultan (de la última a la primera) y las demás toman su ancho mínimo. Prueba `a_narrow_full_view_drops_columns_instead_of_cutting_them`.|
|B40|Vista Detallado|«..» mostraba `?????????` y `?`.|Columnas en blanco para «..».|
|B25|Panel inactivo / Git|El cursor del panel inactivo era gris con texto de color (rojo, azul): ilegible. Igual en la fila resaltada del panel Git («[staged]» verde sobre azul).|El cursor inactivo usa el color de texto normal (conserva el de marcado); en Git las partes de color toman el color de la selección.|
|B17|F7 / Shift+F4|Al crear una carpeta o archivo el cursor no iba a lo creado.|El cursor va a lo creado (a `a` en `a/b/c`). Prueba `a_new_folder_takes_the_cursor_and_one_undo_step`.|
|B18|Shift+F6|Tras renombrar, el cursor saltaba al archivo siguiente.|El cursor sigue al archivo renombrado. Prueba `the_cursor_follows_a_renamed_file`.|
|B21|Deshacer|F7 «a/b/c» guardaba 3 entradas de deshacer.|Una sola entrada; deshacer quita las tres carpetas (solo si siguen vacías) y rehacer las crea.|
|B24|Comprimir|Con varios elementos proponía «file_2.txt.zip» (el primero, con su extensión).|Un archivo: su nombre sin extensión; una carpeta: su nombre; varios: el nombre de la carpeta que los contiene.|
|B14|Conflicto de copia|Las opciones se partían a mitad de etiqueta («[S] Skip / all») en un diálogo de 60 columnas.|El diálogo toma el ancho de sus líneas de opciones; si no cabe, corta entre opciones, nunca dentro de una.|
|B15|Motor de transferencia|La lista de archivos mostraba la ruta absoluta cortada por el final: no se veía el nombre.|Ruta relativa a la carpeta del trabajo, cortada por la izquierda con `…`.|
|B16|Motor de transferencia|Un trabajo terminado mostraba «0 B/s \| ETA --».|Velocidad y tiempo restante solo mientras se mueve.|
|B22|Motor de transferencia|Al abrirse por un conflicto del trabajo #3 seguía seleccionado el #1.|Se selecciona el trabajo que pregunta.|
|B23|Motor de transferencia|Los trabajos de borrado mostraban «Dest:» vacío.|Muestran «En: <carpeta>».|
|B27|Buscar archivos|Resultados en el orden en que terminan los hilos (file_39, 38… 3).|Ordenados por ruta al terminar, con el mismo criterio que los paneles.|
|B28|Buscar archivos|Ir a un resultado de la carpeta ya mostrada borraba los marcados.|Solo se mueve el cursor; los marcados quedan.|
|B29|Árbol (Alt+F10)|Todas las carpetas con «▶»: no se distinguía la estructura.|Líneas de árbol `├─`, `└─`, `│`.|
|B30, B33|Comparar / sincronizar|Un nombre largo tapaba la columna de estado o llegaba al borde.|Nombres y rutas cortados con `…` (las rutas por la izquierda).|
|B31|Comparar / sincronizar|Orden lexicográfico (file_10 antes de file_2) aunque «Tratar dígitos como números» estuviera activo.|Siguen el orden de los paneles.|
|B34|Git|La ayuda ofrecía «[X] Abortar fusión» sin nada en curso.|«[X] Abortar» aparece solo con un merge, cherry-pick o revert en curso.|
|B35|Git|El título decía «Commit All Changes» pero solo confirma lo preparado.|«Commit Staged Changes» / «Confirmar los cambios preparados».|
|B36|Pantalla de terminal|Tras terminar el proceso seguía «F8 Kill».|F8 se oculta al terminar. *El código de salida queda como pregunta (M19).*|
|B37|Plugins|La pestaña «Instalados» vacía no decía nada útil.|Explica que no hay plugins y cómo instalar uno desde el registro.|
|B38|SFTP|«Conexión rechazada», «reset» y «red inalcanzable» se informaban como «tiempo agotado».|Mensajes propios: rechazada (¿hay un servidor en ese puerto?), inalcanzable, tiempo agotado.|
|B20|Errores|Título genérico «Error Dialog».|«Error».|
|B39|Barra F (es)|F7 «MkDir» sin traducir.|«Carpeta».|
|B43|Paneles (es)|«1 marcados».|«1 marcado».|
|B44|Configuración|Cabecera «Editor interno:» con dos puntos, distinta de las demás.|Sin dos puntos.|
|B46|Atributos|Título sin espacios de relleno, pegado al borde.|Con relleno, como los demás diálogos.|
|B48|Visor (es)|El título decía «F2=Hex/Text» (la tecla es F4) y repetía la barra de teclas.|Título «Visor: [Texto] archivo», como en inglés.|
|B47|Textos (es)|Títulos con mayúsculas al estilo inglés («Historial de Navegación de Carpetas», «Modos de Ordenación», «Seleccionar Unidad»).|Unos 100 títulos y etiquetas en mayúscula solo inicial; la documentación en español que los citaba, también.|

**Sin probar** (necesitan algo externo o su permiso): instalar un plugin del registro (descarga), buscar actualizaciones (red), un servidor SFTP/FTP real con datos (solo se probaron los errores de conexión), y los presets Neovim/yazi en profundidad (se probaron los menús y las teclas comunes).

## Parte 2 — Mejoras y características: decida usted

Cada fila tiene una columna **Decisión** vacía. Escriba ahí mismo:

* `✅ Abordar`: entra en el próximo trabajo.
* `⏳ Después`: queda para más adelante.
* `❌ No`: se descarta (si quiere, anote el motivo).

Si elige una de varias opciones, escriba la letra (por ejemplo `✅ b`).

### Valores por defecto

|ID|Área|Propuesta|Detalle|Decisión|
|-|-|-|-|-|
|M01|Orden|¿Activar por defecto «Tratar dígitos como números»?|Hoy `file_10` va antes de `file_2`. Far, Explorer y la mayoría de los gestores modernos ordenan de forma natural.| Abordar |
|M04|Borrar|¿Activar por defecto «Borrar a la papelera»?|Hoy F8 borra definitivamente (con confirmación). La papelera permite recuperar; Shift+Supr seguiría borrando del todo.| Abordar |
|M02|Inicio|¿Qué carpeta muestra el panel derecho al iniciar por primera vez?|Hoy, la carpeta padre de la actual. Opciones: **a)** la misma que el izquierdo, **b)** la carpeta personal, **c)** dejarlo como está.| Abordar. el izquierdo: home de la carpeta personal. el derecho la primera vez el home, siguientes veces ultima carpeta usada. agregar en configuracion variantes de este tema |
|M07|Motor de transferencia|¿Cerrar solo la ventana del Motor al terminar un trabajo pequeño sin errores?|Hoy queda abierta tras copiar un archivo de pocos KB y hay que cerrarla con Esc. Propuesta: cerrar sola si no hubo errores ni conflictos y tardó menos de unos segundos.| Abordar. mantener abierta por defecto. personalizable en las opciones |
|M12|Comprimir|¿Desmarcar los archivos al terminar de comprimir, como hacen copiar y mover?|| Abordar. si desmarcar |

### Flujo de trabajo

|ID|Área|Propuesta|Detalle|Decisión|
|-|-|-|-|-|
|M05|Ayuda|F1 según el contexto|F1 dentro del visor, del editor o de un diálogo abre la ayuda general; podría abrir la sección de esa pantalla.|Abordar|
|M08|Renombrar|Preseleccionar solo el nombre sin la extensión|Como Explorer y Far: escribir reemplaza «informe» y conserva «.pdf». La etiqueta «Renombrar a: <nombre viejo>» confunde (parece que ya se eligió el nombre).|Abordar|
|M09|Borrar|Nombrar el elemento cuando es uno solo|Hoy dice «¿Borrar 1 carpeta(s)?»; mejor «¿Borrar la carpeta "fotos"?».|Abordar|
|M10|Conflicto de copia|Indicar si los archivos son idénticos y ofrecer «Saltar idénticos»|Mismo tamaño y fecha (o mismo hash si está activada la verificación).|Abordar|
|M17|Mensajes|Avisos de éxito no bloqueantes|«Commit realizado» y similares obligan a pulsar Enter; podrían ser una notificación que se va sola (ya existe el sistema de toasts).|Abordar|
|M14|Buscar archivos|Elegir la carpeta de inicio en el diálogo; F3/F4 desde los resultados; «Enviar al panel»|Far permite ver/editar el resultado y volcar la lista a un panel temporal.|Abordar|
|M16|Comparar carpetas|Marcar también en el panel derecho|Hoy solo se marcan las diferencias del izquierdo; los «Solo en el derecho» no se marcan (Far marca ambos).|Abordar. configurable |
|M25|Paneles ocultos|Mostrar la salida del último comando detrás de los paneles|Como la «pantalla de usuario» de Far: Ctrl+O deja ver lo que imprimió el último comando.|Abordar. configurable|
|—|Shift+F4|¿Abrir el archivo nuevo en el editor al crearlo?|Hoy crea un archivo vacío y ahí queda (Far lo abre en el editor).|Abordar. configurable|

### Cómo se muestra la información

|ID|Área|Propuesta|Detalle|Decisión|
|-|-|-|-|-|
|M03|Paneles|Marca de tipo para FIFO, sockets y dispositivos|Hoy se ven como archivos comunes. Propuesta: `\|` FIFO, `=` socket, `#` dispositivo (como `ls -F`).|Abordar. configurable|
|M06|Tema por defecto|Más contraste en bordes y títulos de diálogos|En el tema por defecto el borde y el título de «Configuración» casi no se distinguen del fondo.|Abordar. ademas en distintas consolas se ve distinto, debemos intentar usar los colores de marca. otro  tema con los colores es que muchas veces no se distingue los archivos que selecciono con otros que son coloreados por tipos de archivo. mejorar todo eso.|
|M13|Buscar archivos|Rutas relativas a la carpeta buscada y la línea que coincide; el texto buscado en el título|Al buscar contenido no se ve dónde coincide.|Abordar|
|M15|Información (Ctrl+L)|Mostrarla en el panel pasivo (como Far) en vez de un diálogo; agregar permisos, dueño y espacio libre del disco; misma fecha que el panel||Abordar. configurable |
|M18|Git|Ramas y etiquetas en el historial, grafo opcional; autor, fecha y mensaje en el diff de un commit||Abordar. y configurable |
|M19|Terminal|Mostrar el código de salida («falló, código 2»)|Hoy dice solo «(failed)». Requiere pasar el código desde la capa pty de cada sistema.|Abordar|
|M20|Duplicados|Excluir `.git`, `.hg` y `.svn` por defecto; rutas relativas; indicar la unidad de «Tamaño mínimo»|Hoy lista archivos internos de `.git`: borrarlos rompe el repositorio.|Abordar|
|M21|Configuración|Vista previa en vivo al cambiar de tema||Abordar|
|M22|Atributos (Ctrl+A)|Casillas rwx, dueño/grupo y fechas, además del octal||Abordar|
|M23|Selección de unidad (Alt+F1)|Tamaño, espacio libre y sistema de archivos de cada unidad||Abordar|
|M24|Lista de tareas|Ordenar por CPU/memoria, ocultar hilos del kernel, columna de CPU; aclarar «[r] Reiniciar» (¿reinicia el proceso o recarga la lista?)||Abordar|
|—|Diálogo de diferencias (Ctrl+K)|Explicar el símbolo «≈» en la leyenda||Abordar|
|—|Git|Traducir las etiquetas «[staged]», «[staged+]» y «[remote]» del panel|Hoy están fijas en inglés en el código.|Abordar|

### Características nuevas

|ID|Área|Propuesta|Detalle|Decisión|
|-|-|-|-|-|
|M11|Comprimir|Elegir formato (zip, tar.gz, tar.zst, 7z), nivel y contraseña|Hoy solo ZIP sin opciones.|Abordar|

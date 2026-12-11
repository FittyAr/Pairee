# Atajos de teclado

Pairee no le pide aprender un teclado nuevo. Elija el preset del programa que
sus dedos ya conocen y cada tecla funciona como funcionaba allí. Esta página
explica cómo funcionan las teclas; la lista completa de cada preset está en
las páginas **Teclas:** de esta ayuda y, dentro de Pairee, en la lista de
atajos.

---

## 1. Presets

| Preset | Para quien viene de | En resumen |
| :--- | :--- | :--- |
| **Norton Commander / Far** | Norton Commander, Far Manager, Midnight Commander | `F3` ver, `F5` copiar, `F6` mover, `F7` carpeta, `F8` borrar, lo que escribe va a la línea de comandos, `Alt`+letra búsqueda rápida |
| **Estándar** | Explorador de Windows, VS Code, Total Commander | `Ctrl+C/X/V` con archivos, `Supr` a la papelera, `F2` renombrar, `Ctrl+T` pestañas, escribir salta a un archivo |
| **Neovim** | Vim, Neovim, vifm, oil.nvim, nvim-tree | `hjkl`, `gg`/`G`, `yy`/`dd`/`p`, `/` `n` `N`, líder `Espacio` |
| **yazi** | yazi | `hjkl`, `y`/`x`/`p`, `d`/`D`, `a` crear, `.` ocultos, `~` atajos |

Elija uno la primera vez que abre Pairee, o después en **Opciones →
Configuración → Interfaz → Preajuste de atajos de teclado**, o en la lista de atajos (`Ctrl+←`/`Ctrl+→`
y luego `F5`). Los presets Neovim y yazi conservan todas las teclas F de
Norton Commander, así que `F5` sigue copiando.

La página **Si viene de otro programa** cuenta qué es igual y qué cambia en
cada caso.

---

## 2. La lista de atajos

Ábrala con la tecla de su preset (`Ctrl+K` en Norton, `Ctrl+K Ctrl+S` en
Estándar, `g?` en Neovim, `~` en yazi; `Ctrl+Shift+K` en todos si el terminal
la envía), desde el menú (`F9`) **Opciones → Atajos de teclado...** o desde
**Opciones → Configuración → Interfaz → Atajos de teclado…**.

Muestra cada comando de los paneles, el editor, el visor, las pantallas de
terminal, la línea de comandos y las listas de los diálogos (`Tab` cambia
entre ellos), agrupados por categoría, incluidos los que no tienen tecla y los de sus plugins. Marcas delante de cada fila:

| Marca | Significado |
| :--- | :--- |
| `●` | Usted cambió las teclas de este comando. |
| `⚠` | Un plugin sugirió una tecla que ya estaba en uso, así que no tiene ninguna. |
| `≈` | Sus teclas necesitan un terminal capaz (ver la sección 5). |
| `∅` | Sin tecla: use la paleta de comandos o asígnele una. |

| Tecla | En la lista |
| :--- | :--- |
| *escribir* | Filtra por nombre, id o tecla. |
| `F3` | Pulse cualquier tecla para ver qué hace. |
| `Enter` | Ejecuta la acción marcada. |
| `F2` | Da una tecla nueva a la acción: púlsela (o una secuencia) y `Enter`. Si otra acción la usa, Pairee pregunta antes. |
| `Ins` | Añade una tecla más a la acción. |
| `Supr` | Quita las teclas de la acción. |
| `F8` / `Shift+F8` | Devuelve a la acción (o a todas) las teclas del preset. |
| `Ctrl+←` / `Ctrl+→` | Muestra otro preset; `F5` lo vuelve el activo. |
| `F9` | Guarda el preset con sus cambios como un archivo de preset propio. |

Los cambios se guardan al instante y funcionan enseguida. La **paleta de
comandos** (`Ctrl+Shift+P`, `Ctrl+Alt+P`, `:` en Neovim) lista cada acción con
su tecla. Al escribir se filtra por nombre o id: cada palabra escrita debe
aparecer, primero donde empieza una palabra (`elim` → *Eliminar*), después
dentro de una palabra y después letra por letra al comienzo de las palabras
(`crp` → *Copiar ruta al portapapeles*); letras sueltas repartidas por palabras sin relación no
cuentan.

---

## 3. Cómo funcionan las teclas

- **Chords**: una tecla con modificadores: `F5`, `Ctrl+c`, `Alt+Shift+PageUp`.
  Una letra mayúscula significa `Shift` (`Ctrl+K` es `Ctrl+Shift+k`).
- **Secuencias**: varias teclas una tras otra: `g g`, `Ctrl+w h`. Mientras hay
  una en curso, abajo se ven las teclas que pueden seguir; `Esc` la cancela.
  Una secuencia espera un segundo su siguiente tecla (en yazi espera lo que
  haga falta).
- **La tecla líder** (Neovim: `Espacio`) inicia casi todas las secuencias de
  Neovim: `Espacio f f` busca archivos.
- **Las letras** hacen lo que hacían en su programa: en Norton escriben en la
  línea de comandos, en Estándar saltan al archivo cuyo nombre empieza así, y
  en Neovim y yazi son comandos (una letra sin comando no hace nada; `!`, `;`
  o `:` abren la línea de comandos). Ahí la línea de comandos vacía muestra,
  a su derecha, las teclas de la línea de comandos, la paleta de comandos y
  la lista de atajos (Neovim: `!`, `:`, `Espacio ?`).
- **Búsqueda rápida** (Norton): `Alt` y una letra busca por nombre; siga
  escribiendo, `↑`/`↓` pasan de una coincidencia a otra, `Esc` cierra.
- **Contextos**: los paneles, el editor, el visor, las pantallas de terminal, la
  línea de comandos y las listas de los diálogos tienen sus propias teclas. La ayuda, la lista de pantallas, la paleta de
  comandos y la lista de atajos funcionan en todas partes.

---

## 4. Cambiar teclas en archivos

Todo lo que hace la lista de atajos se escribe en `keybindings.toml`, en la
carpeta de configuración, que también puede editar:

```toml
preset = "norton"

[overrides.all]            # todos los presets
copy = "F5, Ctrl+Alt+c"    # varias teclas: separadas por comas
quick_view = ""            # sin tecla

[overrides.norton]         # solo este preset
"editor.save" = "Ctrl+s"   # las teclas de editor, visor y listas llevan prefijo
"viewer.quit" = "q, Esc"
"plugin.git-blame.toggle" = "Ctrl+Alt+g"
```

Nombrar una acción reemplaza sus teclas, y una tecla que tenía otra acción
pasa a ella. Un preset propio va en la carpeta `keymaps` (`F9` en la lista
escribe uno) y solo lista lo que cambia:

```toml
extends = "neovim"

[options]
typing = "commands"        # cli | type_ahead | commands
leader = "Space"
sequence_timeout = 1000    # milisegundos; 0 espera lo necesario
alt_quick_search = false

[panels]
go_parent = "h, -"

[editor]
save = "Ctrl+s, F2"
```

Los problemas de estos archivos (una acción desconocida, una tecla que no se
puede escribir, dos acciones en una tecla) aparecen en **Opciones →
Configuración → Interfaz → Ver problemas del mapa de teclas…**.

---

## 5. Límites de los terminales

Algunas teclas solo llegan si el terminal las informa; la lista las marca
con `≈`:

- `Ctrl+Shift+letra`, `Ctrl+Enter`, `Ctrl+Tab` y `Ctrl+dígito` necesitan un
  terminal con el protocolo de teclado de kitty (kitty, WezTerm, foot,
  Ghostty, Windows Terminal).
- Los terminales antiguos envían `Ctrl+Alt+1`…`9` igual que `Alt+1`…`9` (ir
  a una pestaña): los accesos a carpetas son también `Ctrl+Alt+H` y luego el
  dígito.
- Los terminales antiguos envían `Shift+F3`, `Ctrl+F3` y `Alt+F3` como una
  respuesta sobre la posición del cursor; en Linux y macOS Pairee las
  distingue y funcionan.
- `Ctrl+i`, `Ctrl+m`, `Ctrl+h` y `Ctrl+[` son lo mismo que `Tab`, `Enter`,
  `Retroceso` y `Esc` en terminales antiguos.
- En Windows `Ctrl+Alt` es `AltGr`: con algunas distribuciones de teclado
  `Ctrl+Alt+2` o `Ctrl+Alt+E` escriben un carácter.
- Algunos terminales se quedan con `F11`, `Alt+F4` o `Alt`+flechas.

Cada acción esencial tiene al menos una tecla que funciona en todas partes, y
todas las acciones están también en la barra de menú (`F9`/`F10`) y en la
paleta de comandos.

---

## 6. Teclas de los plugins

Los plugins sugieren teclas para sus comandos. Una tecla que su preset ya usa
nunca se les da: el comando queda sin tecla (marcado `⚠` en la lista) y
puede asignarle una. Ver **Plugins** para escribir plugins con teclas.

---

## 7. Editor y visor

Pairee edita los archivos siempre con su editor integrado; nunca lanza un
editor externo. Sus comandos (guardar, buscar, copiar, deshacer, cerrar...)
y todas las teclas del visor vienen de su preset y aparecen en las páginas
**Teclas:** y en la lista de atajos. Moverse y seleccionar texto funciona
igual en todos los presets:

| Tecla | En el editor |
| :--- | :--- |
| Flechas, `Inicio` / `Fin`, `RePág` / `AvPág` | Moverse; `Ctrl+Inicio` / `Ctrl+Fin` van al inicio / final del archivo. |
| `Shift` + esas teclas | Seleccionar texto. Arrastrar con el ratón también selecciona. |
| `Alt+Shift` + flechas / `Inicio` / `Fin` (también `Ctrl+Alt+Shift`) | Selección vertical por bloques (columnas), al estilo Far. `Alt` + arrastrar con el ratón también selecciona un bloque. |
| Escribir, `Retroceso`, `Supr` | Reemplazan / borran la selección. |
| `Tab` | Inserta una tabulación, o espacios hasta la siguiente parada si **Expandir tabulaciones** está activo. |

El modo bloque (`Ctrl+B` en todos los presets) hace que `Shift` + flechas y
arrastrar con el ratón seleccionen un bloque vertical, para terminales que se
quedan con `Alt+Shift` + flechas, como Windows Terminal.

Buscar (`F7` / `Ctrl+F`) y buscar y reemplazar (`Ctrl+F7` / `Ctrl+H`)
comparten un diálogo: el patrón, el reemplazo y las opciones *Distinguir
mayúsculas*, *Palabras completas*, *Expresión regular*, *Buscar hacia atrás*
y *Seguir desde el otro extremo*. `Tab` / flechas cambian de fila, `Espacio`
marca una opción y `Ctrl+Arriba` / `Ctrl+Abajo` (o `Alt`) recuperan patrones
y reemplazos anteriores. La coincidencia encontrada queda seleccionada, así
que al escribir se reemplaza; `F3` / `Shift+F7` repiten la búsqueda y
`Alt+F7` / `Shift+F3` buscan en sentido contrario. **Reemplazar** reemplaza
la coincidencia seleccionada y busca la siguiente; **Todos** reemplaza todas
en un solo paso de deshacer. Con *Expresión regular* el patrón usa la
sintaxis del crate `regex` de Rust y el reemplazo puede insertar grupos con
`$1` o `${nombre}`. Las coincidencias nunca cruzan un salto de línea. Las
coincidencias visibles quedan resaltadas hasta pulsar `Esc`.

El editor conserva los finales de línea del archivo (LF o CRLF), el salto de
línea final y el BOM UTF-8. Los archivos en otras codificaciones se
editan y se guardan en la suya; los binarios y los que superan 64 MiB no se
abren (use el visor). Copiar y cortar usan el
portapapeles del sistema; si no está disponible (por SSH o en una sesión
Linux sin entorno gráfico) Pairee guarda el texto en su propio portapapeles,
así que copiar y pegar siguen funcionando entre pantallas de editor.

El visor lee los archivos por bloques, así que incluso los de varios
gigabytes se abren al instante. Su línea de estado muestra la codificación,
la línea actual (o la posición en hexadecimal) y el progreso del indexado o
de una búsqueda. La codificación se detecta sola (marca de orden de bytes,
UTF-16, UTF-8 y, si no, la página de códigos heredada más probable); el
comando de codificación del visor elige otra, y la detección se puede
desactivar en **Opciones → Configuración → Editor/Visor**.

---

## 8. Teclas dentro de los diálogos

Las listas de los diálogos (menús, historiales, selectores) se recorren con
las flechas, `RePág` / `AvPág` e `Inicio` / `Fin`; `Enter` elige y `Esc` cierra.
Los presets Neovim y yazi suman `j` / `k`, `gg` / `G` y `q`. Algunos diálogos
tienen teclas propias, indicadas en su línea inferior. El editor de
asociaciones de archivos:

| Tecla | Acción |
| :--- | :--- |
| `A` / `a` / `Insert` | Añadir una regla. |
| `E` / `e` / `Enter` | Editar la regla marcada. |
| `T` / `t` | Marcar el comando de apertura de la regla como programa de terminal, o no. |
| `D` / `d` / `Supr` | Borrar la regla marcada. |

Los campos de texto (nombres, rutas, máscaras, búsquedas...) se editan igual
en todos los diálogos:

| Tecla | Acción |
| :--- | :--- |
| `←` / `→`, `Inicio` / `Fin` | Mover el cursor. |
| `Retroceso` / `Supr` | Borrar el carácter anterior / bajo el cursor. |
| `Ctrl+A` | Seleccionar todo el texto. |
| `Ctrl+U` / `Ctrl+K` | Borrar desde el cursor hasta el principio / hasta el final. |
| `Ctrl+W` | Borrar la palabra anterior, hasta un espacio (como en una shell). |
| `Ctrl+Retroceso` | Borrar la palabra o el componente de ruta anterior. |
| `Alt+D` / `Ctrl+Supr` | Borrar la palabra o el componente de ruta siguiente. |
| `Ctrl+V` | Pegar. |

Un valor propuesto (el destino de Copiar y Mover, el nombre de un archivo
comprimido o de un enlace nuevo, *Guardar como*, el texto a buscar en el
editor) se abre seleccionado: el primer carácter que se escribe lo
reemplaza, y con una selección `Retroceso` o cualquier tecla de borrado lo
quita entero; una flecha, `Inicio` o `Fin` lo conserva y mueve el cursor.
Las teclas propias de un diálogo van primero: `Ctrl+A` pasa a enmendar en
el mensaje de commit y `Ctrl+U` incluye los archivos sin seguimiento en el
nombre del stash. Las terminales sin el protocolo de teclado de kitty envían
`Ctrl+Retroceso` como `Ctrl+H`; ahí use `Ctrl+W`. En la línea de comandos
bajo los paneles, las letras con `Ctrl` siguen siendo atajos de los paneles.

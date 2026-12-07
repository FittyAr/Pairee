# Preset Neovim: referencia de teclas

Esta página lista las teclas con las que viene el preset; tus cambios no aparecen aquí. Pulsa `Space ?` en Pairee para abrir la lista de atajos, donde puedes buscar cualquier tecla y cambiarla.

- Las letras son comandos; una letra sin comando no hace nada.
- La tecla líder, escrita <leader>, es `Space`.

## Paneles

### Navegación

| Teclas | Acción |
| :--- | :--- |
| `Enter` · `l` | Abrir / ejecutar |
| `Alt+i` · `Ctrl+i` | Adelante |
| `Ctrl+o` | Atrás |
| `Down` · `j` | Bajar |
| `Alt+F2` | Cambiar unidad (panel derecho) |
| `Alt+F1` | Cambiar unidad (panel izquierdo) |
| `Ctrl+Alt+b` | Carpetas favoritas |
| `Ctrl+PageDown` | Entrar en carpeta o archivo comprimido |
| `g h` | Ir a la carpeta personal |
| `Ctrl+\` · `g /` | Ir a la carpeta raíz |
| `-` · `Backspace` · `Ctrl+PageUp` · `h` | Ir a la carpeta superior |
| `Ctrl+Alt+z` | Ir a una carpeta frecuente |
| `Ctrl+Alt+1` · `Ctrl+Alt+h 1` | Ir al acceso a carpeta 1 |
| `Ctrl+Alt+2` · `Ctrl+Alt+h 2` | Ir al acceso a carpeta 2 |
| `Ctrl+Alt+3` · `Ctrl+Alt+h 3` | Ir al acceso a carpeta 3 |
| `Ctrl+Alt+4` · `Ctrl+Alt+h 4` | Ir al acceso a carpeta 4 |
| `Ctrl+Alt+5` · `Ctrl+Alt+h 5` | Ir al acceso a carpeta 5 |
| `Ctrl+Alt+6` · `Ctrl+Alt+h 6` | Ir al acceso a carpeta 6 |
| `Ctrl+Alt+7` · `Ctrl+Alt+h 7` | Ir al acceso a carpeta 7 |
| `Ctrl+Alt+8` · `Ctrl+Alt+h 8` | Ir al acceso a carpeta 8 |
| `Ctrl+Alt+9` · `Ctrl+Alt+h 9` | Ir al acceso a carpeta 9 |
| `Home` · `g g` | Ir al primer elemento |
| `End` · `G` | Ir al último elemento |
| `Ctrl+d` | Media página abajo |
| `Ctrl+u` | Media página arriba |
| `Ctrl+f` · `PageDown` | Página abajo |
| `Ctrl+b` · `PageUp` | Página arriba |
| `Up` · `k` | Subir |
| `Alt+F10` | Árbol de carpetas |

### Selección

| Teclas | Acción |
| :--- | :--- |
| `Space -` | Desmarcar grupo |
| `Space A` | Desmarcar todo |
| `*` · `Space i` | Invertir selección |
| `Insert` · `t` | Marcar / desmarcar elemento |
| `Plus` · `Space Plus` | Marcar grupo |
| `Shift+Plus` · `Space a` | Marcar todo |
| `Ctrl+m` | Restaurar selección |
| `V` · `v` | Selección visual |

### Archivos

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+g` | Aplicar comando |
| `Ctrl+a` · `Space .` | Atributos del archivo |
| `Alt+Delete` | Borrado seguro |
| `Ctrl+Alt+u` | Buscar archivos duplicados |
| `Ctrl+Alt+s` | Calcular tamaño de carpetas |
| `Ctrl+Alt+c` | Comparar archivos |
| `F5` | Copiar al otro panel |
| `a` | Crear archivo o carpeta |
| `F7` | Crear carpeta |
| `Alt+F6` | Crear enlace |
| `Ctrl+z` | Describir archivo |
| `Alt+Backspace` · `u` | Deshacer operación de archivos |
| `F4` · `e` | Editar archivo |
| `F8` | Eliminar |
| `D D` · `Shift+Delete` | Eliminar definitivamente |
| `Alt+F5` | Imprimir archivo |
| `d d` | Mover a la papelera |
| `F6` | Mover al otro panel |
| `Shift+F4` | Nuevo archivo |
| `Ctrl+r` · `Alt+Shift+Backspace` | Rehacer operación de archivos |
| `Ctrl+Shift+F6` · `Space r` | Renombrado múltiple |
| `Shift+F6` · `c w` | Renombrar |
| `c W` | Renombrar (solo el nombre) |
| `Ctrl+Alt+d` | Uso de disco |
| `F3` · `o` | Ver archivo |
| `Alt+F3` | Ver archivo (alternativo) |
| `Ctrl+Alt+x` | Vista de rama (todos los archivos debajo) |

### Portapapeles

| Teclas | Acción |
| :--- | :--- |
| `y y` | Copiar al portapapeles |
| `Ctrl+Insert` · `y n` | Copiar nombre |
| `Alt+Shift+Insert` · `y p` | Copiar ruta al portapapeles |
| `x` | Cortar |
| `p` | Pegar |
| `P` | Pegar sobrescribiendo |
| `Space y` | Vaciar portapapeles de archivos |

### Comprimidos

| Teclas | Acción |
| :--- | :--- |
| `Shift+F3` | Comandos de archivo comprimido |
| `Shift+F1` · `Space z` | Comprimir archivos |
| `Shift+F2` · `Space x` | Extraer archivo comprimido |

### Búsqueda

| Teclas | Acción |
| :--- | :--- |
| `Alt+F7` · `Space f f` | Buscar archivos |
| `/` | Buscar en el panel |
| `N` | Coincidencia anterior |
| `Space F` | Filtro del panel |
| `Ctrl+Alt+f` · `Space /` | Filtro rápido |
| `Alt+F11` | Historial de archivos vistos |
| `Alt+F12` · `Space f r` | Historial de carpetas |
| `Alt+F8` | Historial de comandos |
| `n` | Siguiente coincidencia |

### Vista

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+l` | Actualizar |
| `Ctrl+n` | Alternar nombres largos |
| `Ctrl+Alt+k` | Ciclar modificadores de la barra de teclas |
| `Alt+F9` | Modo de vídeo |
| `g .` · `z a` · `Ctrl+h` | Mostrar / ocultar archivos ocultos |
| `Ctrl+Alt+n` | Mostrar / ocultar barra de teclas |
| `Space v 4` · `Ctrl+4` | Vista: ancha |
| `Space v 1` · `Ctrl+1` | Vista: breve |
| `Space v 3` · `Ctrl+3` | Vista: completa |
| `Space v 9` · `Ctrl+9` | Vista: completa alternativa |
| `Space v 6` · `Ctrl+6` | Vista: descripciones |
| `Space v 5` · `Ctrl+5` | Vista: detallada |
| `Space v 8` · `Ctrl+8` | Vista: enlaces |
| `Space v 2` · `Ctrl+2` | Vista: media |
| `Space v 7` · `Ctrl+7` | Vista: propietarios |

### Orden

| Teclas | Acción |
| :--- | :--- |
| `g s r` | Invertir orden |
| `Ctrl+F12` | Modos de orden |
| `Ctrl+F10` | Ordenar por descripción |
| `Ctrl+F4` · `g s e` | Ordenar por extensión |
| `Ctrl+F9` | Ordenar por fecha de acceso |
| `Ctrl+F8` · `g s c` | Ordenar por fecha de creación |
| `Ctrl+F5` · `g s m` | Ordenar por fecha de modificación |
| `Ctrl+F3` · `g s n` | Ordenar por nombre |
| `Ctrl+F11` | Ordenar por propietario |
| `Ctrl+F6` · `g s s` | Ordenar por tamaño |
| `Ctrl+F7` | Sin ordenar |

### Paneles

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+w w` · `Tab` | Cambiar de panel |
| `Ctrl+w l` | Foco en el panel derecho |
| `Ctrl+w h` | Foco en el panel izquierdo |
| `Ctrl+w x` | Intercambiar paneles |
| `Ctrl+w o` | Mostrar / ocultar ambos paneles |
| `Ctrl+F2` | Mostrar / ocultar panel derecho |
| `Ctrl+p` | Mostrar / ocultar panel inactivo |
| `Ctrl+F1` | Mostrar / ocultar panel izquierdo |
| `K` | Panel de información |
| `Ctrl+t` | Panel de transferencias |
| `Ctrl+q` · `g p` | Vista rápida |

### Pestañas y pantallas

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+Alt+o` | Abrir en pestaña nueva |
| `Ctrl+Alt+w` · `Space t c` | Cerrar pestaña |
| `Alt+1` | Ir a la pestaña 1 |
| `Alt+2` | Ir a la pestaña 2 |
| `Alt+3` | Ir a la pestaña 3 |
| `Alt+4` | Ir a la pestaña 4 |
| `Alt+5` | Ir a la pestaña 5 |
| `Alt+6` | Ir a la pestaña 6 |
| `Alt+7` | Ir a la pestaña 7 |
| `Alt+8` | Ir a la pestaña 8 |
| `Alt+9` | Ir a la pestaña 9 |
| `F12` | Lista de pantallas |
| `Alt+Shift+PageDown` · `Space t >` | Mover pestaña a la derecha |
| `Alt+Shift+PageUp` · `Space t <` | Mover pestaña a la izquierda |
| `Ctrl+Alt+t` · `Space t n` | Nueva pestaña |
| `Ctrl+Shift+Tab` | Pantalla anterior |
| `Ctrl+Tab` | Pantalla siguiente |
| `Alt+Left` · `Alt+PageUp` · `g T` | Pestaña anterior |
| `Alt+PageDown` · `Alt+Right` · `g t` | Pestaña siguiente |

### Git

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+Alt+g` · `Space g g` | Panel de Git |

### Remoto

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+Alt+r` · `Space s s` | Remoto: conectar |
| `Space s d` · `Ctrl+Alt+q` | Remoto: desconectar |

### Herramientas

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+y` | Borrar la línea de comandos |
| `Ctrl+]` | Carpeta derecha a la línea de comandos |
| `Ctrl+[` | Carpeta izquierda a la línea de comandos |
| `Ctrl+e` | Comando anterior |
| `Ctrl+x` | Comando siguiente |
| `Space w` | Lista de tareas |
| `!` | Línea de comandos |
| `F2` · `Space u` | Menú de usuario |
| `Ctrl+Enter` | Nombre a la línea de comandos |
| `F11` | Plugins |
| `Ctrl+Alt+j` | Ruta a la línea de comandos |

### Sistema

| Teclas | Acción |
| :--- | :--- |
| `Space ,` | Ajustes |
| `Space ?` · `g ?` · `Ctrl+K` | Atajos de teclado |
| `F1` | Ayuda |
| `F9` | Barra de menú |
| `Esc` | Cancelar / cerrar |
| `Shift+F9` | Guardar configuración |
| `Menu` · `Shift+F10` · `g x` · `Ctrl+Alt+m` | Menú contextual |
| `:` · `Ctrl+Alt+p` · `Ctrl+P` | Paleta de comandos |
| `F10` · `Space q q` · `Z Z` | Salir |

## Editor

### Selección

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+b` | Modo de selección en bloque |
| `Ctrl+a` · `Ctrl+A` | Seleccionar todo |

### Archivos

| Teclas | Acción |
| :--- | :--- |
| `F8` | Descartar cambios |
| `Ctrl+z` | Deshacer |
| `Ctrl+s` · `F2` | Guardar |
| `Shift+F2` | Guardar como |
| `Ctrl+d` · `Ctrl+r` | Recargar desde el disco |
| `Ctrl+y` · `Ctrl+Z` | Rehacer |

### Portapapeles

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+Insert` · `Ctrl+c` · `Ctrl+C` | Copiar |
| `Ctrl+x` · `Shift+Delete` · `Ctrl+X` | Cortar |
| `Ctrl+v` · `Shift+Insert` · `Ctrl+V` | Pegar |

### Búsqueda

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+f` · `F7` | Buscar |
| `Alt+F7` · `Shift+F3` | Buscar anterior |
| `F3` · `Shift+F7` | Buscar siguiente |
| `Ctrl+F7` · `Ctrl+h` | Buscar y reemplazar |

### Vista

| Teclas | Acción |
| :--- | :--- |
| `F4` | Abrir en el visor |

### Sistema

| Teclas | Acción |
| :--- | :--- |
| `Esc` · `F10` | Cerrar el editor |

## Visor

### Navegación

| Teclas | Acción |
| :--- | :--- |
| `End` · `G` | Ir al final |
| `Home` · `g g` | Ir al inicio |
| `Down` · `j` | Línea abajo |
| `Up` · `k` | Línea arriba |
| `Ctrl+d` · `Ctrl+f` · `PageDown` | Página abajo |
| `Ctrl+b` · `Ctrl+u` · `PageUp` | Página arriba |

### Selección

| Teclas | Acción |
| :--- | :--- |
| `Shift+Down` | Seleccionar línea abajo |
| `Shift+Up` | Seleccionar línea arriba |
| `Shift+PageDown` | Seleccionar página abajo |
| `Shift+PageUp` | Seleccionar página arriba |
| `Ctrl+a` · `Ctrl+A` | Seleccionar todo |

### Archivos

| Teclas | Acción |
| :--- | :--- |
| `F6` | Editar archivo |

### Portapapeles

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+Insert` · `Ctrl+c` · `Ctrl+C` | Copiar la selección |

### Búsqueda

| Teclas | Acción |
| :--- | :--- |
| `/` · `F7` | Buscar |
| `N` · `Shift+F3` | Buscar anterior |
| `F3` · `n` | Buscar siguiente |

### Vista

| Teclas | Acción |
| :--- | :--- |
| `F8` | Codificación |
| `F4` | Vista texto / hexadecimal |

### Sistema

| Teclas | Acción |
| :--- | :--- |
| `Esc` · `F10` · `q` | Cerrar el visor |

## Terminal

### Navegación

| Teclas | Acción |
| :--- | :--- |
| `Shift+Down` | Desplazar abajo |
| `Shift+Up` | Desplazar arriba |
| `Shift+End` | Ir al final de la salida |
| `Shift+Home` | Ir al inicio de la salida |
| `Shift+PageDown` | Página abajo |
| `Shift+PageUp` | Página arriba |
| `Alt+O` · `Alt+o` | Volver a los paneles (sigue ejecutándose) |

### Sistema

| Teclas | Acción |
| :--- | :--- |
| `F10` | Cerrar la pantalla de terminal |
| `F8` | Detener el proceso |

## Línea de comandos

### Archivos

| Teclas | Acción |
| :--- | :--- |
| `Ctrl+w` | Borrar la palabra antes del cursor |
| `Tab` | Completar nombre de archivo o carpeta |

## Listas

### Navegación

| Teclas | Acción |
| :--- | :--- |
| `Down` · `j` | Abajo |
| `Up` · `k` | Arriba |
| `Enter` | Elegir |
| `Home` · `g g` | Primer elemento |
| `Ctrl+d` · `Ctrl+f` · `PageDown` | Página abajo |
| `Ctrl+b` · `Ctrl+u` · `PageUp` | Página arriba |
| `End` · `G` | Último elemento |

### Sistema

| Teclas | Acción |
| :--- | :--- |
| `Esc` · `q` | Cerrar |

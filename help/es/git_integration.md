# Manual de Referencia de Integración con Git

Pairee cuenta con un panel de control de Git completamente integrado que le permite monitorear y gestionar el estado de su repositorio directamente dentro de la interfaz gráfica de terminal (TUI). Utiliza la biblioteca nativa libgit2 para proporcionar operaciones rápidas, seguras y asíncronas.

---

## 1. Acceso a Git y Operaciones de Explorador

### 1.1 Atajos del Panel
* **Atajo de Teclado:** Presione **`Ctrl+Alt+G`** (`Alt+G` en el preset Estándar, también `Espacio g g` en Neovim) dentro de cualquier directorio perteneciente a un repositorio Git.
* **Menú Superior:** Seleccione **`Izquierda`** (o **`Derecha`**) -> **`Panel Git`**.
* El panel se abre al instante y lee el repositorio en segundo plano: el título muestra "⟳ Cargando…" hasta que llegan el estado, el historial, las ramas, los stashes y las etiquetas. Tras una operación (preparar, commit, checkout, fetch…) y al refrescar el panel (`F5`, o `r` en las pestañas Estado, Stash y Etiquetas; en la pestaña Log `r` revierte un commit y en la de Ramas renombra una rama) el panel conserva su contenido mientras se recarga. Los commits más antiguos se cargan en segundo plano al desplazarse hacia abajo en la pestaña Log.
* Las operaciones locales (preparar, quitar del área de preparación, descartar, añadir a `.gitignore`, diffs, commit, stash, ramas, etiquetas, checkout, merge, rebase, reset, cherry-pick, revert, remotos) también se ejecutan en segundo plano: mientras tanto el título muestra "⟳ Trabajando…", una segunda operación espera a que termine la primera y un fallo abre un mensaje de error sobre el panel (`Esc` vuelve a él).

### 1.2 Gestión de Repositorios desde los Paneles de Navegación
* **Inicializar Repositorio (`GitInit`):** Al ubicarse en una carpeta sin repositorio, el menú ofrece **`Inicializar repositorio Git`** para crear un nuevo repositorio en dicha ubicación.
* **Clonar Repositorio (`GitClone`):** Disponible en el menú superior (**`Clonar repositorio...`**). Solicita la URL remota (HTTPS o SSH) y el nombre de la carpeta de destino.
* **Detección Automática:** Pairee detecta el repositorio de cada carpeta local al navegar (rama en el título del panel, distintivos de estado).

### 1.3 Indicadores Visuales en los Paneles de Archivos
* **Rama en el Título:** El encabezado del panel muestra la rama activa actual (ej. `[git: main]`, `[git: feature/xyz]` o `[git: (HEAD desasociado)]`).
* **Distintivos de Estado de Archivos:** Los archivos modificados en el árbol de trabajo se distinguen con insignias y colores:
  - `[M]` (Amarillo): Archivo modificado.
  - `[A]` (Verde): Archivo agregado / preparado (staged).
  - `[?]` (Magenta): Archivo sin rastrear (untracked).
  - `[D]` (Rojo): Archivo eliminado.
  - `[!]` (Rojo Claro): Archivo en conflicto de fusión.

---

## 2. Pestañas Interactivas del Panel de Git

El panel de Git cuenta con cinco pestañas independientes. Utilice las teclas **`Tab`** o **`Shift+Tab`** para alternar entre ellas.

### 2.1 Pestaña de Estado (Status)
Muestra todos los archivos modificados, preparados, desfasados y en conflicto en su árbol de trabajo.
* **Indicadores de Estado:**
  - `[staged]`: Cambios preparados en el índice listos para commit.
  - `[staged+]`: Archivo con cambios en el índice y modificaciones adicionales sin preparar.
  - `M` (Modificado), `A` (Agregado), `D` (Eliminado), `?` (Sin rastrear), `R` (Renombrado), `!` (Conflicto).
* **Comandos de Teclado:**
  - **`Espacio`**: Alterna la preparación del archivo seleccionado (prepara o desprepara).
  - **`a`**: Prepara todos los cambios y archivos nuevos (`git add -A`).
  - **`A`**: Desprepara todos los archivos del índice.
  - **`x` / `Delete`**: Descarta cambios en el archivo seleccionado (solicita confirmación).
  - **`i`**: Agrega el archivo o patrón seleccionado al archivo `.gitignore`.
  - **`c`** (Commit): Abre el diálogo para confirmar cambios preparados.
    - Dentro del diálogo: **`Ctrl+A`** alterna **Amend** (`--amend`) para modificar el commit anterior.
  - **`d`**: Abre el visor Git Diff para inspeccionar diferencias en el archivo seleccionado.
  - **`s`**: Guarda los cambios en la pila de stash (solicita mensaje; **`Ctrl+U`** incluye archivos untracked).
  - **`X`**: Aborta la fusión, cherry-pick o reversión en curso (con confirmación): los archivos que modificó vuelven a HEAD y sus otros cambios locales se conservan.
  - **`f` / `l` / `u`**: Fetch, Pull o Push de sincronización remota.
  - **`Esc`**: Cierra el panel de Git.

### 2.2 Pestaña de Historial (Log)
Muestra el historial de commits de la rama activa con paginación continua y scroll infinito. `v` en la pestaña de Ramas o de Etiquetas muestra aquí el historial de esa rama (local o remota) o etiqueta, con su nombre en la pestaña (`Historial: feature`), para revisar sus commits y hacer cherry-pick a la rama actual; `v` en esta pestaña vuelve a la rama actual. Al refrescar se mantiene la rama mostrada.
* **Columnas de Metadatos:**
  - **Commit Hash:** Identificador hexadecimal corto de 7 caracteres.
  - **Fecha:** Fecha del commit formateada como `AAAA-MM-DD`.
  - **Autor:** Nombre del autor.
  - **Ramas y etiquetas:** Los nombres que apuntan al commit, como los muestra `git log --decorate`: `(HEAD, main, origin/main, tag: v1.0)` antes del mensaje (*Mostrar ramas y etiquetas en el historial*, activado por defecto).
  - **Mensaje:** Primera línea del mensaje del commit.
  - **Grafo** (opcional, *Dibujar el grafo de commits en el historial* en **Configuración → Git**): una columna por línea de historia antes del hash, `●` para el commit y `│` para una línea que continúa; un merge abre una columna para la rama que unió.
* **Comandos de Teclado:**
  - **`Enter`**: Hace checkout del commit en modo **HEAD desasociada** (con confirmación).
  - **`d`**: Abre el visor de diff con los cambios del commit, después de su hash, autor, fecha y mensaje completo como los escribe `git show` (*El diff de un commit empieza con autor, fecha y mensaje*, activado por defecto).
  - **`b` / `n`**: Crea una nueva rama apuntando al commit seleccionado.
  - **`t`**: Crea una nueva etiqueta apuntando al commit seleccionado.
  - **`c`**: Realiza cherry-pick del commit hacia la rama actual (con confirmación).
  - **`r`**: Revierte el commit creando un commit inverso (con confirmación).
  - **`y`**: Copia el hash SHA completo (40 caracteres) al portapapeles.
  - **`s`**: Reset Soft al commit seleccionado (conserva índice y directorio).
  - **`x`**: Reset Mixed al commit seleccionado (reinicia índice, conserva directorio).
  - **`h`**: Reset Hard al commit seleccionado (descarta todos los cambios; la confirmación avisa que los cambios sin confirmar de los archivos con seguimiento no se pueden recuperar).
  - **`v`**: Mientras se muestra otra rama o etiqueta, vuelve al historial de la rama actual.
  - **`Esc`**: Cierra el panel de Git.

### 2.3 Pestaña de Ramas (Branches)
Lista todas las ramas locales y remotas con contadores de commits ahead/behind.
* **Indicadores Visuales:**
  - Rama activa marcada con `*` y resaltada.
  - Ramas remotas etiquetadas con `[remote]` en gris.
  - Indicadores ahead/behind: `[↑X ↓Y]` indica commits adelantados y atrasados respecto al upstream.
* **Comandos de Teclado:**
  - **`Enter`**:
    - En rama local: cambia a dicha rama.
    - En rama remota: realiza checkout creando automáticamente una rama local con upstream vinculado.
  - **`n`**: Crea una nueva rama a partir de HEAD.
  - **`d` / `Delete`**: Elimina la rama seleccionada (locales o remotas, con confirmación).
  - **`r`**: Renombra la rama local seleccionada.
  - **`b`**: Rebasa (rebase) la rama actual sobre la seleccionada (con confirmación).
  - **`m`**: Fusiona (merge) la rama seleccionada en la rama actual (con confirmación).
  - **`R`**: Abre el diálogo de **Gestión de Repositorios Remotos**.
  - **`v`**: Muestra el historial de la rama seleccionada en la pestaña de Historial (para hacer cherry-pick desde ella).
  - **`Esc`**: Cierra el panel de Git.

### 2.4 Pestaña de Stash
Muestra todos los estados guardados en la pila de stash.
* **Comandos de Teclado:**
  - **`Enter` / `a`**: Aplica los cambios del stash seleccionado al directorio de trabajo.
  - **`p`**: Pop del stash (aplica los cambios y lo elimina de la pila).
  - **`d`**: Abre el visor de diff de los cambios contenidos en el stash.
  - **`Delete` / `x`**: Elimina la entrada de stash seleccionada (con confirmación).
  - **`C`**: Limpia todas las entradas de la pila de stash (con confirmación).
  - **`Esc`**: Cierra el panel de Git.

### 2.5 Pestaña de Etiquetas (Tags)
Muestra todas las etiquetas del repositorio (tanto ligeras como anotadas).
* **Columnas de Metadatos:**
  - **Nombre de Etiqueta:** Nombre de referencia de la etiqueta.
  - **Commit:** Hash del commit de destino.
  - **Anotación:** Mensaje descriptivo de la etiqueta anotada (si existe).
* **Comandos de Teclado:**
  - **`Enter`**: Realiza checkout de la etiqueta en modo HEAD desasociada (con confirmación).
  - **`n`**: Crea una nueva etiqueta en el commit HEAD (solicita nombre).
  - **`d` / `Delete`**: Elimina la etiqueta seleccionada (con confirmación).
  - **`u`**: Empuja (push) todas las etiquetas al repositorio remoto.
  - **`v`**: Muestra el historial hasta la etiqueta seleccionada en la pestaña de Historial.
  - **`Esc`**: Cierra el panel de Git.

### 2.6 Fusiones, cherry-picks, reversiones y conflictos
Como en la línea de comandos de Git, una fusión (`m`), un pull (`l`), un cherry-pick (`c`) o una reversión (`r`) cuyo resultado es limpio se confirma (commit) en el acto: las fusiones con el mensaje predeterminado de Git ("Merge branch ..."), los cherry-picks con el mensaje y el autor originales, las reversiones con "Revert ...".

Cuando los cambios entran en conflicto, la operación se detiene a mitad de camino en lugar de rechazarse, igual que `git merge` / `git pull`:
* los archivos en conflicto reciben marcas de conflicto (`<<<<<<<`, `=======`, `>>>>>>>`) y se listan en un mensaje y en la pestaña Estado con `!`;
* el título del panel muestra **FUSIONANDO** (o **CHERRY-PICK EN CURSO**, **REVIRTIENDO**) y la cantidad de conflictos pendientes;
* edite cada archivo y prepárelo con **`Espacio`** para marcarlo como resuelto; cuando no quede ninguno, **`c`** confirma el resultado (una fusión registra ambos padres);
* **`X`** en cambio aborta y devuelve el repositorio a como estaba.

Los cambios locales que la operación sobrescribiría siguen haciendo que falle antes de cambiar nada.

---

## 3. Operaciones Remotas y Autenticación

### 3.1 Sincronización Remota
Desde cualquier pestaña del panel:
* **`f`**: Fetch de cambios desde el remoto upstream.
* **`l`**: Pull de cambios (fetch + merge / fast-forward) desde la rama upstream; los conflictos dejan la fusión en curso (ver 2.6).
* **`u`**: Push de commits locales al remoto (configura `--set-upstream` automáticamente si es necesario). En la pestaña de etiquetas, `u` sube las etiquetas.

### 3.2 Diálogo de Gestión de Remotos (`R`)
Al presionar **`R`** en la pestaña de Ramas:
* Visualice todos los remotos configurados con su URL.
* **`a`**: Agregar un nuevo remoto (solicita nombre y URL).
* **`d` / `Delete`**: Eliminar el remoto seleccionado (con confirmación).

### 3.3 Soporte de Autenticación
* **Claves SSH:** Negociación automática con el agente SSH activo y claves estándar `~/.ssh/id_ed25519`, `~/.ssh/id_ecdsa` y `~/.ssh/id_rsa`.
* **HTTPS:** Integración completa con asistentes de credenciales del sistema (Git Credential Manager en Windows, Keychain en macOS y libsecret en Linux).

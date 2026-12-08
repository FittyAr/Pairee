# Manual de Conexiones Remotas (SFTP, FTP, FTPS, WebDAV, S3)

Pairee puede mostrar un servidor remoto en cualquiera de los paneles y copiar entre dos lugares cualesquiera: local ↔ remoto y remoto ↔ remoto (por ejemplo, de un servidor FTP directamente a un bucket S3). Los protocolos son SFTP (SSH), FTP, FTPS (FTP con TLS explícito), WebDAV (HTTP o HTTPS) y S3 (Amazon S3 y almacenes compatibles como MinIO, Garage, Ceph o Cloudflare R2).

---

## 1. Abrir el administrador de conexiones

1. **Atajo de teclado:** pulse **`Ctrl+Alt+R`** (también `<leader>ss` en el preset Neovim).
2. **Menú:** **`Izquierda`** (o **`Derecha`**) → **`Conectar a un servidor...`**.

La conexión se abre en el panel que estaba activo.

---

## 2. El diálogo de conexión

La columna izquierda lista las conexiones guardadas con su protocolo, p. ej. `backup (SFTP)`. Use las flechas (o haga clic) para mostrar una en los campos de la derecha. `Tab` / `Mayús+Tab` recorren la lista, los campos y los botones. Solo se muestran los campos que usa el protocolo: **Ruta de clave** solo en SFTP, **Puerto** en todos salvo S3.

| Campo | Significado |
| :--- | :--- |
| **Nombre** | Una etiqueta para la conexión guardada. |
| **Protocolo** | SFTP (SSH: elíjalo para conectarse por SSH), FTP, FTPS, WebDAV, WebDAV (HTTPS) o S3. Se cambia con `←` / `→` o `Espacio`. Un puerto que era el predeterminado del protocolo anterior pasa al del nuevo. |
| **Host** (**Bucket** en S3) | El nombre o la IP del servidor; en S3, el bucket. |
| **Puerto** | Vacío usa el predeterminado del protocolo (22, 21, 80 o 443). S3 no lo usa. |
| **Usuario** (**Clave de acceso** en S3) | El nombre de inicio de sesión. FTP y WebDAV entran de forma anónima sin él; S3 usa entonces `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY`. |
| **Contraseña** (**Clave secreta** en S3; **Frase de clave** en SFTP con Ruta de clave) | Se guarda donde dice **Guardar clave** (ver §5). Puede quedar vacía: Pairee la pide al conectar. En SFTP con archivo de clave es la frase de contraseña de la clave. |
| **Guardar clave** | `[x]` (lo predeterminado): la contraseña se guarda con la conexión y la fila dice dónde: `en Secret Service` (el llavero del sistema; *Llavero de macOS*, *Admin. de credenciales* en Windows), `en config.toml (texto plano)` cuando no hay llavero y lo autorizó, o `imposible: no hay llavero` (se conserva hasta cerrar Pairee). `[ ]` (`Espacio` la cambia): la contraseña no se guarda en ningún sitio, la que se guardó antes se borra del llavero y se pide en cada conexión. |
| **Ruta de clave** | Solo SFTP: su archivo de clave privada. Vacío: se prueban el ssh-agent y las claves predeterminadas de `~/.ssh`. |
| **Carpeta** | La carpeta que se abre al conectar (vacío: su carpeta personal en un servidor SFTP, la raíz en los demás). En WebDAV y S3 es la raíz del panel (un prefijo de claves en S3). |
| **Opciones S3** | Solo S3: `endpoint=https://minio.local:9000&region=eu-west-1&path_style=true`. Sin endpoint se usa AWS. |
| **Opciones TLS** | FTPS y WebDAV (HTTPS): `ca=/ruta/al/cert.pem` confía en los certificados de ese archivo PEM (una autoridad privada, o el certificado autofirmado del propio servidor) además de los del sistema; `insecure=true` desactiva la verificación de certificados (Pairee avisa cada vez que se conecta: cualquiera en el camino de red podría leer la contraseña). Se combinan con `&`. |

### Certificados (FTPS, WebDAV sobre HTTPS)
Pairee comprueba el certificado del servidor con las autoridades de confianza del sistema, como un navegador. Cuando un servidor presenta un certificado en el que el sistema no confía (autofirmado, o de una autoridad privada), Pairee muestra su **huella SHA-256** y pregunta:
* **Enter** confía en él para ese servidor (host y puerto) desde ahora: se guarda como `certs/<host>_<puerto>.pem` en la carpeta de configuración (borre el archivo para olvidarlo). Antes, compare la huella con la que le dio el administrador del servidor.
* **Esc** lo rechaza y la conexión falla.

Para una autoridad privada que usan varios servidores, ponga su certificado en un archivo PEM y agregue `ca=<archivo>` a las opciones TLS.

### Claves de host (SFTP)
Pairee comprueba la clave de host del servidor con `~/.ssh/known_hosts`, el archivo que usa OpenSSH. Cuando el servidor todavía no está en ese archivo (o el archivo no existe), Pairee muestra el servidor (host y puerto), el tipo de clave y su **huella SHA256** en la forma en que la muestra `ssh` (`SHA256:...`), y pregunta:
* **Aceptar una vez** confía en la clave solo para esta conexión (también para sus terminales y reconexiones); la próxima vez se vuelve a preguntar.
* **Aceptar y guardar** agrega la clave a `~/.ssh/known_hosts` (`host` para el puerto 22, `[host]:puerto` para los demás; el archivo y la carpeta se crean legibles solo por usted), así que desde entonces se confía en ella, también desde `ssh`.
* **Rechazar** (seleccionado al principio, también `Esc`) la rechaza y la conexión falla.

Elija con `←` / `→` y confirme con `Intro`. Antes, compare la huella con la que le dio el administrador del servidor (en el servidor: `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub`).

Un servidor cuya clave está en `known_hosts` pero es **distinta** se rechaza siempre, con un aviso que muestra la huella de la clave nueva: alguien podría estar interceptando la conexión. Solo si el administrador confirma que la clave cambió, quite la línea anterior de `known_hosts` (`ssh-keygen -R host`) y vuelva a conectar.

Botones: **Conectar**, **Guardar** (actualiza la conexión mostrada, renombrada si cambió su nombre; si no se muestra ninguna, agrega una nueva), **Guardar como** (agrega los campos como una conexión nueva con otro nombre y deja la mostrada como estaba), **Eliminar** y **Cancelar**. Conectar no guarda.

---

## 3. Contraseñas y frases de contraseña pedidas cuando hacen falta

Si una conexión necesita un secreto que Pairee no tiene, se abre un pequeño diálogo de **Autenticación** mientras la conexión sigue en segundo plano:

* un servidor SFTP que acepta contraseñas cuando no funcionó ninguna clave, agente ni contraseña;
* la frase de contraseña de una clave SSH cifrada (el archivo configurado o una clave predeterminada de `~/.ssh`);
* la contraseña de una conexión FTP, WebDAV o S3 con usuario pero sin contraseña guardada, o cuya contraseña fue rechazada;
* fetch, pull y push de Git con una clave cifrada en `~/.ssh`.

Lo que escribe se oculta. `Intro` lo envía y `Esc` cancela (la conexión se detiene con un mensaje). Las contraseñas escritas ahí se usan solo para ese inicio de sesión; guárdelas en la conexión para conservarlas. La frase de contraseña de un archivo de clave se recuerda hasta cerrar Pairee, así que volver a conectar con esa clave no la pide otra vez; para conservarla entre ejecuciones, escríbala en el campo **Frase de clave** de la conexión con **Guardar clave** activado.

---

## 4. Trabajar en un panel remoto

El título del panel muestra el protocolo y el servidor, p. ej. `[FTP: usuario@host]`. Un panel S3 muestra el bucket y el servidor donde está, p. ej. `[S3: fotos (minio.lan:9000)]`, nunca la clave de acceso.

* **Navegación:** `Intro` abre carpetas, `Retroceso` / `..` sube. En SFTP los enlaces simbólicos se muestran como aquello a lo que apuntan, igual que en los paneles locales: un enlace a una carpeta se abre como carpeta, un enlace a un archivo muestra el tamaño y la fecha del archivo, y un enlace roto sigue siendo un enlace, marcado con `!` en el color de error.
* **F5 / F6 (Copiar / Mover):** entre un panel remoto y uno local, o entre dos paneles remotos de cualquier protocolo. Las transferencias corren en segundo plano con el progreso del panel de transferencias, preguntas de conflicto, reintentos, verificación y reanudación. Mover dentro de una misma conexión es un renombrado en el servidor (y se puede deshacer). Los enlaces simbólicos entre el disco local y un servidor SFTP (OpenSSH) se recrean como enlaces con el mismo destino, también los rotos, salvo que la copia siga u omita los enlaces. FTP, WebDAV y S3 no admiten enlaces: allí un enlace a un archivo se copia como el archivo, y los enlaces a carpetas y los rotos se omiten; el trabajo termina entonces con un aviso que los nombra en lugar de como un éxito.
* **Las fechas de modificación** de los archivos subidos se conservan (con *Conservar fechas*) donde el protocolo permite fijarlas: siempre en SFTP; en FTP cuando el servidor lista `MFMT` o `SITE UTIME` en `FEAT` (ProFTPD, Pure-FTPd, FileZilla Server...; vsftpd no tiene ninguno); en WebDAV cuando el servidor deja escribir `getlastmodified`, o `lastmodified` como lo aceptan Nextcloud y ownCloud (Apache `mod_dav` y nginx no). En los demás casos, y siempre en S3, el archivo subido queda con la fecha de la subida.
* **Renombrar (`Shift+F6`; `F2` en el preset Estándar), F7 (Crear carpeta), F8 (Eliminar):** en el servidor (eliminar no se puede deshacer).
* **F3 / F4:** ver, o editar mediante una copia local temporal que se sube al guardar (antes se comprueba si cambió en el servidor).
* **Ctrl+A (Atributos):** solo SFTP.
* La actualización automática consulta carpetas remotas solo con `auto_refresh_ssh` activado.

---

## 5. Dónde se guardan los secretos

Las contraseñas, las frases de clave escritas en el campo Contraseña y las claves secretas de S3 de las conexiones con **Guardar clave** activado se guardan en el llavero del sistema (Administrador de credenciales de Windows, Llavero de macOS, Secret Service en Linux), nunca en `config.toml`; la fila **Guardar clave** del diálogo nombra el sitio. Si el llavero no se puede usar se conservan solo durante la sesión, salvo que ponga `passwords_in_config = true` en la sección `[security]` de `config.toml`. Con **Guardar clave** desactivado (`save_password = false` en la entrada `[[connections]]`) no se guarda nada y la contraseña se pide en cada conexión. Las conexiones guardadas por versiones anteriores siguen guardando su contraseña, como antes. Si el llavero no se puede leer al iniciar (bloqueado, no disponible momentáneamente), la contraseña guardada no se toca y se vuelve a leer al conectar.

Las conexiones guardadas por versiones anteriores (`[[ssh_presets]]`) se leen como conexiones SFTP y sus entradas del llavero se mueven automáticamente.

---

## 6. Desconectar

**`Izquierda`** / **`Derecha`** → **`Desconectar`** (`Ctrl+Alt+Q`; `<leader>sd` en el preset Neovim) devuelve el panel al disco local y cierra la conexión, salvo que otro panel o pestaña todavía la muestre. Elegir una unidad local en el menú de unidades (`Alt+F1` / `Alt+F2`) u otra carpeta también devuelve el panel al disco local; esa conexión se cierra cuando ningún panel ni pestaña la muestra y lleva 30 segundos sin tráfico. Las transferencias y los comandos que siguen en curso la mantienen abierta, y vuelve a abrirse, sin preguntar, si algo la necesita después (deshacer, volver atrás en el historial de carpetas).

En SFTP, los comandos ejecutados en un panel remoto (la línea de comandos y su terminal) usan la propia sesión SSH del panel, como un canal nuevo: no vuelven a iniciar sesión.

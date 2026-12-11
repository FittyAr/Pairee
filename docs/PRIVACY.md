Privacy Policy for Pairee

Last updated: December 2026

The Pairee application is committed to protecting the privacy of its users. This privacy policy describes the handling of information when using our command-line interface (CLI) tool.

1. Information Collection and Use
Pairee is a local application. All file processing is performed locally on the user's device. It never collects, transmits or shares personal information, identification data, or the contents, names or locations of your files.

Optional diagnostics (off unless you turn them on). On first start Pairee asks once whether it may send diagnostics to its developer's server (atalaya.fitty.ar); the preselected answer and Esc both mean "send nothing". You can change the answer at any time in Settings → System → Diagnostics (`telemetry_crash_reports` and `telemetry_usage_stats` in `config.toml`). Setting the environment variable `DO_NOT_TRACK=1` or `PAIREE_NO_TELEMETRY=1` turns diagnostics off entirely and the question is not asked.
- Error reports (only if you allow them): when Pairee crashes, the panic message with file names, paths, quoted text, server and host names, addresses, numbers that could identify something, and your user name removed, plus the source file and line in Pairee's code where it happened; when Pairee's own code records an internal error, only the source file, line and module — never the error text. Each report also carries the Pairee version, the operating system kind (Windows, Linux, macOS), the CPU architecture and how Pairee was installed (winget, AUR, .deb…). A report is first saved as readable JSON in the data folder (`telemetry/pending`), where you can inspect it, and sent in the background or on the next start; turning error reports off deletes the reports not yet sent.
- Anonymous usage statistics (only if you allow them): at most once a day, the Pairee version, operating system kind, CPU architecture, installation method, interface language, keymap preset, Linux distribution and version, and terminal program name (as the terminal reports it). It carries no identifier, so pings from the same computer cannot be linked to each other.
- Never sent: file or folder names, paths, file contents, server names or connection details, credentials, user or computer names, settings, history, bookmarks, plugin data, the log file, or any per-user or per-install identifier. The receiving server does not store IP addresses and keeps reports for 30 days.

2. Internet Connectivity
Apart from the optional diagnostics above, Pairee sends no telemetry, usage statistics or personal data. It contacts the network in the following cases:
- Update check: unless disabled, when it starts Pairee makes one request, at most once an hour, to the GitHub API (api.github.com, latest release of the Pairee repository) to learn whether a newer version exists. As with any HTTPS request, GitHub can see the IP address and the program's user-agent. To disable it, set `auto_update_check = false` in `config.toml`. Downloading an update only happens when you accept it.
- Plugin registry: installing, checking or updating plugins reads the plugin index, manifests and block list from the project's registry branch on GitHub (raw.githubusercontent.com). This happens only when you use the plugin manager or the `pairee plugin` commands. Plugins you install may have their own network access, subject to their declared permissions.
- 7-Zip (Windows): when Pairee runs on Windows and the standalone 7-Zip console executable is not yet present, it downloads it in the background from the 7-Zip project's GitHub releases (github.com/ip7z/7zip), checked against a pinned SHA-256 hash, to support archive formats the built-in code does not handle. On Linux and macOS the system 7z is used and nothing is downloaded.
- Remote connections: FTP, SFTP/SSH, S3 and WebDAV connections are made only to the servers you configure and open yourself. Credentials are used only for that server.
- Git: git operations (fetch, pull, push, clone) run only on your request, against the remotes of your own repositories.

3. Changes to this Privacy Policy
We reserve the right to update this policy in the future if new features are introduced that require it. Any modifications will be published directly in this space or within the project's official repository.

For any questions or inquiries regarding the local operation of this tool, you may get in touch through the developer's official support channels.

-----------------

Política de Privacidad para Pairee

Última actualización: Diciembre de 2026

La aplicación Pairee se compromete a proteger la privacidad de sus usuarios. Esta política de privacidad describe el tratamiento de la información al utilizar nuestra herramienta de línea de comandos (CLI).

1. Recopilación y Uso de Información
Pairee es una aplicación local. Todo el procesamiento de archivos se realiza de forma local en el dispositivo del usuario. Nunca recopila, transmite ni comparte información personal, datos de identificación, ni el contenido, los nombres o la ubicación de sus archivos.

Diagnóstico opcional (desactivado salvo que usted lo active). En el primer inicio Pairee pregunta una sola vez si puede enviar diagnósticos al servidor de su desarrollador (atalaya.fitty.ar); la respuesta preseleccionada y Esc significan «no enviar nada». Puede cambiar la respuesta en cualquier momento en Ajustes → Sistema → Diagnóstico (`telemetry_crash_reports` y `telemetry_usage_stats` en `config.toml`). La variable de entorno `DO_NOT_TRACK=1` o `PAIREE_NO_TELEMETRY=1` desactiva el diagnóstico por completo y la pregunta no se muestra.
- Informes de errores (solo si los permite): cuando Pairee falla, el mensaje del fallo sin nombres de archivo, rutas, texto entre comillas, nombres de servidores o equipos, direcciones, números que puedan identificar algo ni su nombre de usuario, más el archivo y la línea del código de Pairee donde ocurrió; cuando el propio código de Pairee registra un error interno, solo el archivo, la línea y el módulo — nunca el texto del error. Cada informe incluye además la versión de Pairee, el tipo de sistema operativo (Windows, Linux, macOS), la arquitectura de la CPU y cómo se instaló Pairee (winget, AUR, .deb…). El informe se guarda primero como JSON legible en la carpeta de datos (`telemetry/pending`), donde puede revisarlo, y se envía en segundo plano o en el siguiente inicio; desactivar los informes borra los que aún no se enviaron.
- Estadísticas de uso anónimas (solo si las permite): como mucho una vez al día, la versión de Pairee, el tipo de sistema operativo, la arquitectura de la CPU, el método de instalación, el idioma de la interfaz, el esquema de teclado, la distribución de Linux y su versión, y el nombre del programa de terminal (tal como lo informa el terminal). No lleva ningún identificador, así que los avisos de un mismo equipo no pueden relacionarse entre sí.
- Nunca se envía: nombres de archivos o carpetas, rutas, contenido de archivos, nombres de servidores o datos de conexión, credenciales, nombres de usuario o de equipo, ajustes, historial, marcadores, datos de plugins, el archivo de registro ni ningún identificador de usuario o de instalación. El servidor que los recibe no guarda direcciones IP y conserva los informes 30 días.

2. Conectividad a Internet
Aparte del diagnóstico opcional descrito arriba, Pairee no envía telemetría, estadísticas de uso ni datos personales. Accede a la red en los siguientes casos:
- Búsqueda de actualizaciones: salvo que se desactive, al iniciarse Pairee hace una petición, como mucho una vez por hora, a la API de GitHub (api.github.com, última versión del repositorio de Pairee) para saber si existe una versión más nueva. Como en cualquier petición HTTPS, GitHub puede ver la dirección IP y el agente de usuario del programa. Para desactivarla, ponga `auto_update_check = false` en `config.toml`. La descarga de una actualización solo ocurre si usted la acepta.
- Registro de plugins: instalar, comprobar o actualizar plugins lee el índice, los manifiestos y la lista de bloqueo desde la rama de registro del proyecto en GitHub (raw.githubusercontent.com). Solo ocurre cuando usa el gestor de plugins o los comandos `pairee plugin`. Los plugins que instale pueden tener su propio acceso a la red, según los permisos que declaren.
- 7-Zip (Windows): cuando Pairee se ejecuta en Windows y el ejecutable de consola independiente de 7-Zip aún no está presente, lo descarga en segundo plano desde las versiones publicadas del proyecto 7-Zip en GitHub (github.com/ip7z/7zip), verificado con un hash SHA-256 fijado, para dar soporte a formatos de archivo que el código integrado no maneja. En Linux y macOS se usa el 7z del sistema y no se descarga nada.
- Conexiones remotas: las conexiones FTP, SFTP/SSH, S3 y WebDAV se hacen solo a los servidores que usted configura y abre. Las credenciales se usan únicamente para ese servidor.
- Git: las operaciones de git (fetch, pull, push, clone) se ejecutan solo a petición suya, contra los remotos de sus propios repositorios.

3. Cambios a esta Política de Privacidad
Nos reservamos el derecho de actualizar esta política en el futuro si se introducen nuevas funcionalidades que así lo requieran. Cualquier modificación será publicada directamente en este espacio o en el repositorio oficial del proyecto.

Para cualquier duda o consulta sobre el funcionamiento local de la herramienta, puede ponerse en contacto a través de los canales oficiales de soporte del desarrollador.

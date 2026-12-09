# hash-check

Verificá descargas y copias sin salir de los paneles. Poné el cursor sobre un
archivo y ejecutá uno de estos comandos (también están en la paleta de
comandos, `Ctrl+Alt+P`).

## Comandos

**Copy file hash** — `Ctrl+Alt+e s` (Neovim `<leader>ps`, yazi `Alt+p s`).
Copia al portapapeles el hash del archivo bajo el cursor (SHA-256 salvo que
los ajustes digan otro).

**Compare file with a hash...** — `Ctrl+Alt+e m` (Neovim `<leader>pm`,
yazi `Alt+p m`). Pide el hash esperado (pegalo desde la página de descarga)
y dice si el archivo coincide. MD5, SHA-1, SHA-256, SHA-384 y SHA-512 se
distinguen por el largo; se ignoran el prefijo `sha256:` y un nombre de
archivo al final.

**Verify checksum list** — `Ctrl+Alt+e v` (Neovim `<leader>pv`, yazi
`Alt+p v`). Con el cursor sobre `SHA256SUMS`, `*.sha256`, `*.md5`...
comprueba cada archivo que lista (en la misma carpeta) y muestra un informe
en la Vista rápida (`Ctrl+Q`): primero los que fallan, faltan o no se pueden
leer. La Vista rápida sigue mostrando el último informe de esa lista hasta
que la lista cambie.

Las listas pueden usar el formato GNU (`<hash>  <archivo>`,
`<hash> *<archivo>`) o el BSD (`SHA256 (<archivo>) = <hash>`); se ignoran las
líneas vacías y las que empiezan con `#`.

Para cambiar las teclas, en `keybindings.toml`:
`plugin.hash-check.copy`, `plugin.hash-check.compare`,
`plugin.hash-check.verify`.

## Ajustes

Abrí el administrador de plugins (`F11`), elegí hash-check y pulsá `c`:

- `algorithm` (inicial `sha256`): hash que copia *Copy file hash*: `md5`,
  `sha1`, `sha256`, `sha384` o `sha512`.
- `uppercase` (inicial `false`): copiar los hashes en mayúsculas.
- `max_entries` (inicial `1000`): máximo de líneas de una lista que se
  comprueban.

## Requisitos y permisos

Los hashes los calculan las herramientas del sistema, así que hay que confiar
en el plugin (`t` en el administrador de plugins): `sha256sum` y compañía
(GNU coreutils) en Linux, `shasum` y `md5` en macOS y los BSD, `certutil` en
Windows. En el modo seguro solo se pueden ejecutar esos programas. Funciona
solo en carpetas locales.

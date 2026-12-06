## [Unreleased]

### Added

- Optional diagnostics, off unless you turn them on: the first start asks once (preselected and Esc: send nothing), and Settings → System → Diagnostics has both switches. Error reports send, for a crash, the panic message with paths, file and host names, quoted text and the user name removed plus the source line, and for an internal error only the source line; the anonymous daily ping sends version, system kind, install method, language, keymap preset, Linux distribution and terminal program, with no identifier. Reports wait as readable JSON in the data folder (`telemetry/pending`). `DO_NOT_TRACK=1` or `PAIREE_NO_TELEMETRY=1` turns it all off. See `docs/PRIVACY.md`.

### Improved

### Changed

### Deprecated

### Removed

### Fixed

- SFTP: a Key Path that is not a key file (a folder, or the server folder typed in the wrong field) says what Key Path is for: a private key file on this computer, left empty to log in with the password, with the server folder going in Folder. It used to say only that the file did not exist.

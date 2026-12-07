//! On-disk representation of a text file opened in the built-in editor.
//!
//! The editor works on a `Vec<String>` of lines. This module converts between
//! that and the bytes on disk while remembering the details needed to write
//! the file back unchanged: encoding, line ending style, trailing newline and
//! byte-order mark.
//!
//! A file that is not UTF-8 is decoded with the encoding the viewer detects
//! (a legacy code page, UTF-16...) and written back in it, but only when
//! decoding and encoding again gives back the very same bytes: anything
//! else (binary data, damaged text) is refused so that saving cannot
//! corrupt it.

use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};
use std::io;
use std::path::Path;
use std::time::SystemTime;

/// Largest file the built-in editor opens (same cap as the viewer).
pub const EDITOR_MAX_BYTES: u64 = crate::ui::viewer::VIEWER_MAX_BYTES;

const UTF8_BOM: &str = "\u{feff}";

/// Line terminator used when the file is written back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineEnding {
    #[default]
    Lf,
    CrLf,
}

impl LineEnding {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
        }
    }

    /// Short label for the status line.
    pub fn label(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::CrLf => "CRLF",
        }
    }
}

/// Formatting details preserved across load → save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextFormat {
    pub line_ending: LineEnding,
    pub trailing_newline: bool,
    pub bom: bool,
    /// The encoding the file is read and written in.
    pub encoding: &'static Encoding,
}

impl Default for TextFormat {
    fn default() -> Self {
        Self {
            line_ending: LineEnding::default(),
            trailing_newline: false,
            bom: false,
            encoding: UTF_8,
        }
    }
}

/// File-system facts captured when the file was read or last written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiskStamp {
    pub modified: Option<SystemTime>,
    pub read_only: bool,
}

impl DiskStamp {
    /// Current stamp of `path`; a missing file yields the default stamp.
    pub fn of(path: &Path) -> Self {
        std::fs::metadata(path)
            .map(|m| Self {
                modified: m.modified().ok(),
                read_only: m.permissions().readonly(),
            })
            .unwrap_or_default()
    }
}

/// Why a file could not be opened in the editor.
#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    TooLarge(u64),
    /// Binary data, or text that its encoding does not give back byte for
    /// byte.
    NotText,
}

/// The text cannot be stored in the file's encoding: it holds `char`,
/// which that encoding has no code for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unencodable {
    pub char: char,
    pub encoding: &'static Encoding,
}

impl std::fmt::Display for Unencodable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = crate::config::localization::t("editor_error_unencodable")
            .replacen("{}", self.encoding.name(), 1)
            .replacen(
                "{}",
                &format!("{} (U+{:04X})", self.char, u32::from(self.char)),
                1,
            );
        f.write_str(&message)
    }
}

impl std::error::Error for Unencodable {}

/// A file read from disk, split into editor lines.
#[derive(Debug, Clone)]
pub struct LoadedText {
    pub lines: Vec<String>,
    pub format: TextFormat,
    pub stamp: DiskStamp,
}

/// Splits `text` into lines and detects its format. A file is CRLF when
/// every line ends in `\r\n` (the `\r` then never stays in a line); with
/// mixed endings it is LF and each `\r` stays in its line, so saving
/// writes back exactly what was read.
pub fn parse(text: &str) -> (Vec<String>, TextFormat) {
    let (bom, body) = match text.strip_prefix(UTF8_BOM) {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let newlines = body.matches('\n').count();
    let line_ending = if newlines > 0 && body.matches("\r\n").count() == newlines {
        LineEnding::CrLf
    } else {
        LineEnding::Lf
    };
    let trailing_newline = body.ends_with('\n');
    let content = body.strip_suffix('\n').unwrap_or(body);
    let lines = content
        .split('\n')
        .map(|l| match line_ending {
            LineEnding::CrLf => l.strip_suffix('\r').unwrap_or(l).to_string(),
            LineEnding::Lf => l.to_string(),
        })
        .collect();
    (
        lines,
        TextFormat {
            line_ending,
            trailing_newline,
            bom,
            encoding: UTF_8,
        },
    )
}

/// Joins `lines` back into file content using `format`.
pub fn serialize(lines: &[String], format: &TextFormat) -> String {
    let mut out = String::new();
    if format.bom {
        out.push_str(UTF8_BOM);
    }
    out.push_str(&lines.join(format.line_ending.as_str()));
    if format.trailing_newline {
        out.push_str(format.line_ending.as_str());
    }
    out
}

/// `text` (a byte-order mark included, as U+FEFF) in `encoding`.
pub fn encode(text: &str, encoding: &'static Encoding) -> Result<Vec<u8>, Unencodable> {
    // encoding_rs writes UTF-16 as UTF-8 (the Web never sends it).
    let utf16 = |big_endian: bool| {
        text.encode_utf16()
            .flat_map(|unit| match big_endian {
                true => unit.to_be_bytes(),
                false => unit.to_le_bytes(),
            })
            .collect()
    };
    match encoding {
        e if e == UTF_8 => Ok(text.as_bytes().to_vec()),
        e if e == UTF_16LE => Ok(utf16(false)),
        e if e == UTF_16BE => Ok(utf16(true)),
        _ => {
            let (bytes, _, unmappable) = encoding.encode(text);
            if !unmappable {
                return Ok(bytes.into_owned());
            }
            let mut buf = [0; 4];
            let char = text
                .chars()
                .find(|c| encoding.encode(c.encode_utf8(&mut buf)).2)
                .unwrap_or(char::REPLACEMENT_CHARACTER);
            Err(Unencodable { char, encoding })
        }
    }
}

/// Decodes a whole file: UTF-8 when it is valid UTF-8, else the encoding
/// the viewer would detect. `None` for binary data and for text that would
/// not be written back byte for byte.
fn decode(bytes: Vec<u8>) -> Option<(String, &'static Encoding)> {
    let bytes = match String::from_utf8(bytes) {
        Ok(text) => return Some((text, UTF_8)),
        Err(e) => e.into_bytes(),
    };
    let detected = crate::fs::text::detect(&bytes, true, crate::fs::text::EncodingPolicy::Detect);
    if detected.binary || detected.encoding == UTF_8 {
        return None;
    }
    // The byte-order mark stays in the text (U+FEFF), as `parse` expects.
    let (text, malformed) = detected.encoding.decode_without_bom_handling(&bytes);
    if malformed || encode(&text, detected.encoding).ok()? != bytes {
        return None;
    }
    Some((text.into_owned(), detected.encoding))
}

/// Reads `path` for editing, in its own encoding. Binary files and text
/// that would not be saved back unchanged are refused.
pub fn load(path: &Path) -> Result<LoadedText, LoadError> {
    let size = std::fs::metadata(path).map_err(LoadError::Io)?.len();
    if size > EDITOR_MAX_BYTES {
        return Err(LoadError::TooLarge(size));
    }
    let bytes = std::fs::read(path).map_err(LoadError::Io)?;
    let (text, encoding) = decode(bytes).ok_or(LoadError::NotText)?;
    let (lines, mut format) = parse(&text);
    format.encoding = encoding;
    Ok(LoadedText {
        lines,
        format,
        stamp: DiskStamp::of(path),
    })
}

/// Writes `lines` to `path` and returns the new disk stamp.
///
/// The file is replaced atomically, keeping its permissions; a symbolic
/// link is followed (the link stays and its target is written), and a file
/// with other hard links is rewritten in place so every name sees the text.
pub fn save(path: &Path, lines: &[String], format: &TextFormat) -> anyhow::Result<DiskStamp> {
    let data = encode(&serialize(lines, format), format.encoding)?;
    let target = link_target(path);
    match std::fs::metadata(&target).ok() {
        Some(meta) if has_other_links(&meta) => std::fs::write(&target, data)?,
        Some(meta) => match crate::config::write_atomic(&target, &data) {
            Ok(()) => std::fs::set_permissions(&target, meta.permissions())?,
            // No temporary file can be made (or renamed) in a folder that is
            // not writable, though the file itself may be: rewrite it in
            // place, as other editors do.
            Err(e) if crate::fs::is_permission_denied(&e) => std::fs::write(&target, data)?,
            Err(e) => return Err(e),
        },
        None => crate::config::write_atomic(&target, &data)?,
    }
    Ok(DiskStamp::of(path))
}

/// The file a symbolic link at `path` points to (`path` itself otherwise,
/// or when the link is broken).
fn link_target(path: &Path) -> std::path::PathBuf {
    let is_link = std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink());
    match is_link {
        true => std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()),
        false => path.to_path_buf(),
    }
}

#[cfg(unix)]
fn has_other_links(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.nlink() > 1
}

#[cfg(not(unix))]
fn has_other_links(_meta: &std::fs::Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(text: &str) {
        let (lines, format) = parse(text);
        assert_eq!(serialize(&lines, &format), text, "roundtrip of {text:?}");
    }

    #[test]
    fn roundtrips_preserve_bytes() {
        for text in [
            "",
            "a",
            "a\n",
            "a\nb",
            "a\r\nb\r\n",
            "\u{feff}héllo\r\nwörld",
            "\n\n",
            "tab\there\n",
            "mixed\nline\r\nends",
            "a\r\nb\nc\r\n",
        ] {
            roundtrip(text);
        }
    }

    #[test]
    fn detects_crlf_and_strips_cr() {
        let (lines, format) = parse("one\r\ntwo\r\n");
        assert_eq!(lines, vec!["one", "two"]);
        assert_eq!(format.line_ending, LineEnding::CrLf);
        assert!(format.trailing_newline);
        assert!(!format.bom);
    }

    #[test]
    fn empty_file_has_one_empty_line() {
        let (lines, format) = parse("");
        assert_eq!(lines, vec![String::new()]);
        assert!(!format.trailing_newline);
    }

    #[test]
    fn load_rejects_binary_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bin.dat");
        std::fs::write(&path, [0x00, 0x01, 0x02, 0xff, 0x00, 0x80, 0x07, 0x00]).unwrap();
        assert!(matches!(load(&path), Err(LoadError::NotText)));
    }

    /// A Latin-1 file is edited as text and saved back in its encoding;
    /// a character it cannot hold is refused instead of written as `&#…;`.
    #[test]
    fn a_legacy_encoding_is_edited_and_saved_in_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("latin1.txt");
        let mut body = b"caf\xe9 se\xf1or\r\n".to_vec();
        body.extend_from_slice(b"ni\xf1o peque\xf1o y \xe1rbol\r\n");
        std::fs::write(&path, &body).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.format.encoding, encoding_rs::WINDOWS_1252);
        assert_eq!(loaded.lines[0], "café señor");
        let mut lines = loaded.lines;
        lines[0].push_str(" ¡sí!");
        save(&path, &lines, &loaded.format).unwrap();
        let mut expected = b"caf\xe9 se\xf1or \xa1s\xed!\r\n".to_vec();
        expected.extend_from_slice(b"ni\xf1o peque\xf1o y \xe1rbol\r\n");
        assert_eq!(std::fs::read(&path).unwrap(), expected);

        lines[0].push('€');
        lines[0].push('→');
        let err = save(&path, &lines, &loaded.format).unwrap_err();
        let unencodable = err
            .downcast_ref::<Unencodable>()
            .expect("names the character");
        assert_eq!(unencodable.char, '→');
        assert_eq!(std::fs::read(&path).unwrap(), expected, "left as it was");
    }

    #[test]
    fn utf16_with_a_bom_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("u16.txt");
        let text = "\u{feff}hola\r\nmundo ñ\r\n";
        let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        std::fs::write(&path, &bytes).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.format.encoding, encoding_rs::UTF_16LE);
        assert!(loaded.format.bom);
        assert_eq!(loaded.lines, ["hola", "mundo ñ"]);
        save(&path, &loaded.lines, &loaded.format).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }

    #[test]
    fn save_then_load_keeps_crlf() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("win.txt");
        std::fs::write(&path, "a\r\nb\r\n").unwrap();
        let loaded = load(&path).unwrap();
        let mut lines = loaded.lines;
        lines[1].push('!');
        save(&path, &lines, &loaded.format).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\r\nb!\r\n");
    }

    #[cfg(unix)]
    #[test]
    fn save_keeps_mode_symlinks_and_hard_links() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("run.sh");
        std::fs::write(&script, "echo a\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let link = dir.path().join("link.sh");
        std::os::unix::fs::symlink(&script, &link).unwrap();
        let hard = dir.path().join("hard.sh");
        std::fs::hard_link(&script, &hard).unwrap();
        let (lines, format) = parse("echo b\n");

        save(&link, &lines, &format).unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&script).unwrap(), "echo b\n");
        assert_eq!(std::fs::read_to_string(&hard).unwrap(), "echo b\n");
        let mode = std::fs::metadata(&script).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);

        std::fs::remove_file(&hard).unwrap();
        save(&script, &parse("echo c\n").0, &format).unwrap();
        let mode = std::fs::metadata(&script).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755, "atomic replace keeps the mode");
    }

    /// QA-07: a writable file in a read-only folder is saved in place; a
    /// read-only file there still fails, saying why.
    #[cfg(unix)]
    #[test]
    fn save_a_writable_file_in_a_read_only_folder() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let ro = dir.path().join("ro");
        std::fs::create_dir(&ro).unwrap();
        let file = ro.join("f.txt");
        let locked = ro.join("locked.txt");
        std::fs::write(&file, "a\n").unwrap();
        std::fs::write(&locked, "a\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o444)).unwrap();
        std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o555)).unwrap();
        let root = std::fs::File::create(ro.join("probe")).is_ok();
        let (lines, format) = parse("b\n");

        let saved = save(&file, &lines, &format);
        let refused = save(&locked, &lines, &format);
        std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o755)).unwrap();
        if root {
            return; // Running as root: nothing is denied.
        }
        saved.unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "b\n");
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o644);
        let names: Vec<_> = std::fs::read_dir(&ro).unwrap().collect();
        assert_eq!(names.len(), 2, "no temporary file is left behind");
        let err = refused.unwrap_err();
        assert!(crate::fs::is_permission_denied(&err), "{err:#}");
        assert_eq!(std::fs::read_to_string(&locked).unwrap(), "a\n");
    }
}

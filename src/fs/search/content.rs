//! "Containing text": whether a file holds the searched text, whatever its
//! encoding. Text files are decoded with the encoding the viewer would
//! detect (UTF-8, UTF-16, legacy code pages) and searched with the
//! viewer's matcher; binary files are searched byte by byte. Invalid bytes
//! never end the search early. Files of any size are searched as a stream,
//! one chunk at a time, with the end of each chunk carried into the next so
//! a match across the boundary is still found.

use crate::fs::text::encoding::{EncodingPolicy, detect};
use crate::fs::text::search::Matcher;
use std::io::Read;
use std::path::Path;

/// Bytes read per step (cancellation is checked between steps; the
/// encoding is detected on the first one).
const CHUNK: usize = 1024 * 1024;

/// Longest line kept whole while looking for a match in it; a longer one
/// keeps only its end (a match cut there is still found).
const MAX_LINE: usize = 1024 * 1024;

/// Characters of a matching line shown in the results.
const SHOWN_LINE: usize = 200;

/// The first line of a text file holding the searched text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedLine {
    /// 1-based.
    pub number: u64,
    /// The line, trimmed and cut to [`SHOWN_LINE`] characters.
    pub text: String,
}

/// Where `needle` is in the file at `path`: `None` when it is not there,
/// `Some(None)` in a binary file (no lines), else the first line holding
/// it. `cancelled` is polled while reading.
pub fn find_in_file(
    path: &Path,
    needle: &str,
    case_sensitive: bool,
    cancelled: &dyn Fn() -> bool,
) -> Option<Option<MatchedLine>> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut chunk = vec![0u8; CHUNK];
    let first = read_chunk(&mut file, &mut chunk, cancelled)?;
    let detected = detect(&chunk[..first], first < CHUNK, EncodingPolicy::Detect);
    let mut search: Box<dyn Search> = if detected.binary {
        Box::new(BytesSearch::new(needle.as_bytes(), case_sensitive))
    } else {
        Box::new(TextSearch {
            decoder: detected.encoding.new_decoder_without_bom_handling(),
            matcher: Matcher::new(needle, case_sensitive),
            // Case folding can lengthen text: keep a margin.
            keep_chars: needle.chars().count() * 2,
            carry: String::new(),
            line: 1,
        })
    };
    let mut data = &chunk[detected.bom_len.min(first)..first];
    let mut last = first < CHUNK;
    loop {
        if let Some(found) = search.feed(data, last) {
            return Some(found);
        }
        if last {
            return None;
        }
        let n = read_chunk(&mut file, &mut chunk, cancelled)?;
        data = &chunk[..n];
        last = n < CHUNK;
    }
}

/// Fills `buf` as far as the file allows; `None` when reading failed or
/// the search was cancelled.
fn read_chunk(
    file: &mut std::fs::File,
    buf: &mut [u8],
    cancelled: &dyn Fn() -> bool,
) -> Option<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        if cancelled() {
            return None;
        }
        match file.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    Some(filled)
}

/// A search fed one chunk at a time.
trait Search {
    /// What [`find_in_file`] returns once the needle was seen (`last`: no
    /// more data follows).
    fn feed(&mut self, data: &[u8], last: bool) -> Option<Option<MatchedLine>>;
}

/// Text decoded as a stream (a character cut by a chunk boundary is
/// completed by the next chunk) and searched line by line.
struct TextSearch {
    decoder: encoding_rs::Decoder,
    matcher: Matcher,
    keep_chars: usize,
    /// The line being read, not ended yet.
    carry: String,
    /// Number of the line in `carry`.
    line: u64,
}

impl Search for TextSearch {
    fn feed(&mut self, data: &[u8], last: bool) -> Option<Option<MatchedLine>> {
        let capacity = self
            .decoder
            .max_utf8_buffer_length(data.len())
            .unwrap_or(data.len() * 3);
        let mut text = std::mem::take(&mut self.carry);
        text.reserve(capacity);
        let _ = self.decoder.decode_to_string(data, &mut text, last);
        let mut rest = text.as_str();
        while let Some(end) = rest.find('\n') {
            let line = &rest[..end];
            if self.matcher.matches(line) {
                return Some(Some(self.found(line)));
            }
            self.line += 1;
            rest = &rest[end + 1..];
        }
        if self.matcher.matches(rest) {
            return Some(Some(self.found(rest)));
        }
        // A very long line keeps only its end (enough for a match across
        // the chunk boundary).
        let keep = if rest.len() > MAX_LINE {
            let cut = rest
                .char_indices()
                .rev()
                .nth(self.keep_chars.saturating_sub(1))
                .map_or(0, |(i, _)| i);
            &rest[cut..]
        } else {
            rest
        };
        self.carry = keep.to_string();
        None
    }
}

impl TextSearch {
    fn found(&self, line: &str) -> MatchedLine {
        MatchedLine {
            number: self.line,
            text: line.trim().chars().take(SHOWN_LINE).collect(),
        }
    }
}

/// Raw bytes (ASCII case folding when not case-sensitive).
struct BytesSearch {
    needle: Vec<u8>,
    case_sensitive: bool,
    carry: Vec<u8>,
}

impl BytesSearch {
    fn new(needle: &[u8], case_sensitive: bool) -> Self {
        Self {
            needle: needle.to_vec(),
            case_sensitive,
            carry: Vec::new(),
        }
    }
}

impl Search for BytesSearch {
    fn feed(&mut self, data: &[u8], _last: bool) -> Option<Option<MatchedLine>> {
        if self.needle.is_empty() {
            return Some(None);
        }
        let mut haystack = std::mem::take(&mut self.carry);
        haystack.extend_from_slice(data);
        let found = haystack.windows(self.needle.len()).any(|window| {
            if self.case_sensitive {
                window == self.needle.as_slice()
            } else {
                window.eq_ignore_ascii_case(&self.needle)
            }
        });
        let keep = self.needle.len() - 1;
        self.carry = haystack[haystack.len().saturating_sub(keep)..].to_vec();
        found.then_some(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contains(bytes: &[u8], needle: &str) -> bool {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        std::fs::write(&path, bytes).unwrap();
        find_in_file(&path, needle, false, &|| false).is_some()
    }

    #[test]
    fn the_first_matching_line_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        std::fs::write(&path, "one\ntwo\n   the Needle is here  \nneedle again\n").unwrap();
        let found = find_in_file(&path, "needle", false, &|| false);
        assert_eq!(
            found,
            Some(Some(MatchedLine {
                number: 3,
                text: "the Needle is here".into()
            }))
        );
        std::fs::write(&path, b"\x00bin needle").unwrap();
        assert_eq!(find_in_file(&path, "needle", false, &|| false), Some(None));
    }

    #[test]
    fn finds_text_after_invalid_utf8_and_in_legacy_encodings() {
        let mut latin1 = b"first line\n\xe9t\xe9 caf\xe9\n".to_vec();
        latin1.extend_from_slice(b"needle here\n");
        assert!(contains(&latin1, "needle"));
        assert!(contains(&latin1, "CAFÉ"));
        let utf16: Vec<u8> = "\u{feff}hello wörld"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert!(contains(&utf16, "WÖRLD"));
        assert!(!contains(b"plain text", "missing"));
    }

    #[test]
    fn binary_files_are_searched_by_bytes() {
        assert!(contains(b"\x00\x01binary\x00Marker\xff", "marker"));
        assert!(!contains(b"\x00\x01binary\x00", "marker"));
    }

    #[test]
    fn cancellation_stops_reading() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        std::fs::write(&path, b"needle").unwrap();
        assert!(find_in_file(&path, "needle", true, &|| true).is_none());
    }

    /// Big files are searched too (they used to be skipped past 16 MiB),
    /// and a match cut by a chunk boundary is found.
    #[test]
    fn large_files_and_matches_across_chunks_are_found() {
        let mut text = "x".repeat(17 * 1024 * 1024).into_bytes();
        text.extend_from_slice("end ñandú".as_bytes());
        assert!(contains(&text, "ÑANDÚ"));

        let mut across = vec![b'a'; CHUNK - 3];
        across.extend_from_slice("café needle".as_bytes());
        assert!(contains(&across, "café needle"));

        let mut binary = vec![0u8; CHUNK - 2];
        binary.extend_from_slice(b"Marker");
        assert!(contains(&binary, "marker"));
        assert!(!contains(&binary, "other"));
    }
}

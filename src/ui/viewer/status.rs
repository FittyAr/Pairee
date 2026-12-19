//! Bottom status line of the viewer: encoding, position, background work.

use super::state::{HEX_ROW_BYTES, ViewerMode, ViewerState};
use crate::config::localization::t;

/// Separator between status fields.
const SEP: &str = " │ ";

/// `" UTF-8 │ Line 12 of 3400 │ Indexing… 40% "` and similar.
/// `rows`: the rows of text shown (hex mode names the bytes on screen).
pub(crate) fn status_text(state: &ViewerState, search_progress: Option<u8>, rows: usize) -> String {
    // An image has no text encoding: its size in pixels and format instead.
    let mut fields = match (&state.mode, &state.image_data) {
        (ViewerMode::Image, Some(image)) => vec![image_text(&state.path, image)],
        (ViewerMode::Image, None) => Vec::new(),
        _ => vec![state.doc.encoding().name().to_string()],
    };
    let indexing = state.doc.index_progress();
    match state.mode {
        ViewerMode::Text => {
            let total = state.doc.line_count();
            let total = format!("{total}{}", if indexing.is_some() { "+" } else { "" });
            // The cursor line (highlighted), not the first one shown.
            let current = (state.cursor + 1).min(state.content_rows().max(1));
            fields.push(
                t("viewer_status_line")
                    .replacen("{}", &current.to_string(), 1)
                    .replacen("{}", &total, 1),
            );
        }
        ViewerMode::Hex => {
            let len = state.doc.len();
            let first = (state.scroll * HEX_ROW_BYTES) as u64;
            let end = ((state.scroll + rows.max(1)) * HEX_ROW_BYTES) as u64;
            let last = end.min(len).saturating_sub(1).max(first.min(len));
            fields.push(
                t("viewer_status_offset")
                    .replacen("{}", &format!("0x{first:X}"), 1)
                    .replacen("{}", &format!("0x{last:X}"), 1)
                    .replacen("{}", &bytesize::ByteSize::b(len).to_string(), 1),
            )
        }
        ViewerMode::Image => {}
    }
    if state.as_admin {
        fields.push(t("viewer_status_admin"));
    }
    if let Some(pct) = indexing {
        fields.push(t("viewer_indexing").replacen("{}", &pct.to_string(), 1));
    }
    if let Some(pct) = search_progress {
        fields.push(t("viewer_searching").replacen("{}", &pct.to_string(), 1));
    } else if let Some(notice) = &state.notice {
        fields.push(notice.clone());
    }
    format!(" {} ", fields.join(SEP))
}

/// `"640 × 480 · PNG"`: the image's size in pixels and its file format.
fn image_text(path: &std::path::Path, image: &image::DynamicImage) -> String {
    let format = path
        .extension()
        .map(|e| e.to_string_lossy().to_uppercase())
        .unwrap_or_default();
    t("viewer_status_image")
        .replacen("{}", &image.width().to_string(), 1)
        .replacen("{}", &image.height().to_string(), 1)
        .replacen("{}", &format, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_encoding_position_and_search_progress() {
        let mut state = ViewerState::from_text("a.txt".into(), vec!["x".into(), "y".into()]);
        let text = status_text(&state, None, 20);
        assert!(text.contains("UTF-8"), "{text}");
        assert!(text.contains('2'), "{text}");
        state.notice = Some("nope".into());
        assert!(status_text(&state, None, 20).contains("nope"));
        assert!(!status_text(&state, Some(42), 20).contains("nope"));
        assert!(status_text(&state, Some(42), 20).contains("42"));
    }

    /// Text mode names the cursor line (highlighted), not the first line
    /// shown; hex mode the bytes on screen, in hex, and the size.
    #[test]
    fn the_position_is_the_cursor_line_and_the_bytes_shown() {
        let lines = (0..50).map(|n| n.to_string()).collect();
        let mut state = ViewerState::from_text("a.txt".into(), lines);
        state.scroll = 10;
        state.cursor = 14;
        let line = t("viewer_status_line")
            .replacen("{}", "15", 1)
            .replacen("{}", "50", 1);
        assert!(status_text(&state, None, 20).contains(&line));

        state.mode = ViewerMode::Hex;
        state.scroll = 1;
        let text = status_text(&state, None, 2);
        let size = bytesize::ByteSize::b(state.doc.len()).to_string();
        let offsets = t("viewer_status_offset")
            .replacen("{}", "0x10", 1)
            .replacen("{}", "0x2F", 1)
            .replacen("{}", &size, 1);
        assert!(text.contains(&offsets), "{text}");
    }
}

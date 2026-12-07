use ratatui::style::Style;
use ratatui::text::Span;

#[derive(Debug, Clone)]
pub struct HotkeyString {
    pub clean_text: String,
    pub hotkey: Option<char>,
}

/// One piece of a label: plain text, or the character marked as its hotkey.
enum Piece {
    Text(char),
    Hotkey(char),
}

/// Splits a label into plain characters and hotkey markers.
///
/// `&x` marks `x` as the hotkey (only the first one counts). `&&` is a literal
/// `&`, and so is an `&` followed by a space or ending the label, so that
/// "Language & Plugins" reads as written.
fn pieces(text: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut marked = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '&' {
            out.push(Piece::Text(c));
            continue;
        }
        match chars.peek() {
            Some('&') => {
                chars.next();
                out.push(Piece::Text('&'));
            }
            Some(&next) if !next.is_whitespace() => {
                chars.next();
                out.push(if marked {
                    Piece::Text(next)
                } else {
                    marked = true;
                    Piece::Hotkey(next)
                });
            }
            _ => out.push(Piece::Text('&')),
        }
    }
    out
}

/// Parses a string with an '&' prefix to indicate a hotkey character.
/// Returns the text without the '&' and the extracted hotkey character (lowercase).
pub fn parse_hotkey(text: &str) -> HotkeyString {
    let mut clean_text = String::new();
    let mut hotkey = None;
    for piece in pieces(text) {
        match piece {
            Piece::Text(c) => clean_text.push(c),
            Piece::Hotkey(c) => {
                hotkey = Some(c.to_ascii_lowercase());
                clean_text.push(c);
            }
        }
    }
    HotkeyString { clean_text, hotkey }
}

/// The text of a label without its hotkey marker, for places that show it plain.
pub fn strip_hotkey(text: &str) -> String {
    parse_hotkey(text).clean_text
}

/// Renders a string with an '&' prefix into a vector of Spans,
/// applying `hotkey_style` to the character immediately following the '&'.
pub fn render_hotkey_spans(
    text: &str,
    base_style: Style,
    hotkey_style: Style,
) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut current_text = String::new();
    for piece in pieces(text) {
        match piece {
            Piece::Text(c) => current_text.push(c),
            Piece::Hotkey(c) => {
                if !current_text.is_empty() {
                    spans.push(Span::styled(std::mem::take(&mut current_text), base_style));
                }
                spans.push(Span::styled(c.to_string(), hotkey_style));
            }
        }
    }
    if !current_text.is_empty() {
        spans.push(Span::styled(current_text, base_style));
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_marked_letter_is_the_hotkey() {
        let parsed = parse_hotkey("Sort &by... ");
        assert_eq!(parsed.clean_text, "Sort by... ");
        assert_eq!(parsed.hotkey, Some('b'));
    }

    #[test]
    fn an_ampersand_between_words_is_shown_as_written() {
        let parsed = parse_hotkey("&Language & Plugins");
        assert_eq!(parsed.clean_text, "Language & Plugins");
        assert_eq!(parsed.hotkey, Some('l'));
        let text: String = render_hotkey_spans("&Language & Plugins", Style::new(), Style::new())
            .iter()
            .map(|s| s.content.as_ref())
            .collect();
        assert_eq!(text, "Language & Plugins");
    }

    #[test]
    fn a_doubled_ampersand_is_a_literal_one() {
        let parsed = parse_hotkey("Fish&&Chips &x");
        assert_eq!(parsed.clean_text, "Fish&Chips x");
        assert_eq!(parsed.hotkey, Some('x'));
        assert_eq!(strip_hotkey("trailing &"), "trailing &");
    }
}

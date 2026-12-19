//! Theme colors for the terminal at hand: `#RRGGBB` colors are drawn
//! exactly where the terminal has 24-bit color, and as the nearest of its
//! 256 or 16 colors elsewhere, so a theme looks alike in every terminal
//! instead of turning into whatever an unsupported escape gives.

use crate::config::settings::types::ColorDepth;
use ratatui::style::Color;
use std::sync::OnceLock;

/// `setting`, with `Auto` resolved from the environment (once).
pub fn effective(setting: ColorDepth) -> ColorDepth {
    static DETECTED: OnceLock<ColorDepth> = OnceLock::new();
    match setting {
        // Tests draw the exact colors, whatever terminal runs them.
        ColorDepth::Auto if cfg!(test) => ColorDepth::TrueColor,
        ColorDepth::Auto => *DETECTED.get_or_init(|| detect(|key| std::env::var(key).ok())),
        other => other,
    }
}

/// Terminals known to draw 24-bit color by `TERM_PROGRAM`.
const TRUECOLOR_PROGRAMS: [&str; 6] = [
    "iTerm.app",
    "WezTerm",
    "vscode",
    "ghostty",
    "Hyper",
    "Tabby",
];

/// `TERM` prefixes of terminals that draw 24-bit color.
const TRUECOLOR_TERMS: [&str; 5] = [
    "xterm-kitty",
    "alacritty",
    "foot",
    "wezterm",
    "xterm-ghostty",
];

/// What the environment (`var`) says the terminal draws. Unknown
/// terminals get 256 colors, which nearly all of them draw.
fn detect(var: impl Fn(&str) -> Option<String>) -> ColorDepth {
    let colorterm = var("COLORTERM").unwrap_or_default().to_ascii_lowercase();
    let program = var("TERM_PROGRAM").unwrap_or_default();
    let term = var("TERM").unwrap_or_default();
    if matches!(colorterm.as_str(), "truecolor" | "24bit")
        || var("WT_SESSION").is_some()
        || TRUECOLOR_PROGRAMS.contains(&program.as_str())
        || term.contains("direct")
        || term.contains("truecolor")
        || TRUECOLOR_TERMS.iter().any(|t| term.starts_with(t))
    {
        ColorDepth::TrueColor
    } else if program == "Apple_Terminal" || term.contains("256") {
        ColorDepth::Ansi256
    } else if term == "linux" || term == "dumb" || term.starts_with("vt") {
        ColorDepth::Ansi16
    } else if term.is_empty() && cfg!(windows) {
        // The Windows console draws 24-bit color since Windows 10.
        ColorDepth::TrueColor
    } else {
        ColorDepth::Ansi256
    }
}

/// `color` as the terminal of `depth` can draw it.
pub fn adapt(color: Color, depth: ColorDepth) -> Color {
    match (color, depth) {
        (Color::Rgb(r, g, b), ColorDepth::Ansi256) => Color::Indexed(nearest_256((r, g, b))),
        (Color::Rgb(r, g, b), ColorDepth::Ansi16) => nearest_16((r, g, b)),
        (Color::Indexed(i), ColorDepth::Ansi16) if i >= 16 => nearest_16(indexed_rgb(i)),
        _ => color,
    }
}

type Rgb = (u8, u8, u8);

/// Distance between two colors, weighted the way the eye weighs them.
fn distance(a: Rgb, b: Rgb) -> u32 {
    let d = |x: u8, y: u8| u32::from(x.abs_diff(y)).pow(2);
    2 * d(a.0, b.0) + 4 * d(a.1, b.1) + 3 * d(a.2, b.2)
}

/// Levels of the 6×6×6 color cube of the 256-color palette.
const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// The color of entry `i` (16–255) of the 256-color palette.
fn indexed_rgb(i: u8) -> Rgb {
    if i >= 232 {
        let level = 8 + 10 * (i - 232);
        return (level, level, level);
    }
    let i = i - 16;
    (
        CUBE[usize::from(i / 36)],
        CUBE[usize::from(i / 6 % 6)],
        CUBE[usize::from(i % 6)],
    )
}

/// The entry of the 256-color palette nearest to `rgb` (cube or grays;
/// the first 16 are left out, each terminal draws them its own way).
fn nearest_256(rgb: Rgb) -> u8 {
    (16..=255)
        .min_by_key(|&i| distance(rgb, indexed_rgb(i)))
        .unwrap_or(16)
}

/// The 16 terminal colors as xterm draws them.
const ANSI16: [(Color, Rgb); 16] = [
    (Color::Black, (0, 0, 0)),
    (Color::Red, (205, 0, 0)),
    (Color::Green, (0, 205, 0)),
    (Color::Yellow, (205, 205, 0)),
    (Color::Blue, (0, 0, 238)),
    (Color::Magenta, (205, 0, 205)),
    (Color::Cyan, (0, 205, 205)),
    (Color::Gray, (229, 229, 229)),
    (Color::DarkGray, (127, 127, 127)),
    (Color::LightRed, (255, 0, 0)),
    (Color::LightGreen, (0, 255, 0)),
    (Color::LightYellow, (255, 255, 0)),
    (Color::LightBlue, (92, 92, 255)),
    (Color::LightMagenta, (255, 0, 255)),
    (Color::LightCyan, (0, 255, 255)),
    (Color::White, (255, 255, 255)),
];

/// The terminal color nearest to `rgb`.
fn nearest_16(rgb: Rgb) -> Color {
    ANSI16
        .iter()
        .min_by_key(|(_, c)| distance(rgb, *c))
        .map_or(Color::Reset, |(color, _)| *color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn detect_with(vars: &[(&str, &str)]) -> ColorDepth {
        let vars: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        detect(|key| vars.get(key).cloned())
    }

    #[test]
    fn the_environment_tells_the_depth() {
        let cases: [(&[(&str, &str)], ColorDepth); 6] = [
            (
                &[("COLORTERM", "truecolor"), ("TERM", "xterm-256color")],
                ColorDepth::TrueColor,
            ),
            (&[("TERM", "xterm-kitty")], ColorDepth::TrueColor),
            (
                &[
                    ("TERM_PROGRAM", "Apple_Terminal"),
                    ("TERM", "xterm-256color"),
                ],
                ColorDepth::Ansi256,
            ),
            (&[("TERM", "screen-256color")], ColorDepth::Ansi256),
            (&[("TERM", "linux")], ColorDepth::Ansi16),
            (&[("TERM", "xterm")], ColorDepth::Ansi256),
        ];
        for (vars, depth) in cases {
            assert_eq!(detect_with(vars), depth, "{vars:?}");
        }
        assert_eq!(effective(ColorDepth::Ansi16), ColorDepth::Ansi16);
    }

    #[test]
    fn rgb_colors_become_the_nearest_terminal_color() {
        let brand = Color::Rgb(0x1A, 0xA4, 0xD7);
        assert_eq!(adapt(brand, ColorDepth::TrueColor), brand);
        assert_eq!(adapt(brand, ColorDepth::Ansi256), Color::Indexed(38));
        assert_eq!(adapt(brand, ColorDepth::Ansi16), Color::Cyan);
        assert_eq!(
            adapt(Color::Rgb(0x0E, 0x17, 0x25), ColorDepth::Ansi16),
            Color::Black
        );
        assert_eq!(
            adapt(Color::Rgb(255, 255, 255), ColorDepth::Ansi256),
            Color::Indexed(231)
        );
        assert_eq!(
            adapt(Color::Rgb(128, 128, 128), ColorDepth::Ansi256),
            Color::Indexed(244)
        );
        // Named colors stay as they are: the user picked the terminal's own.
        assert_eq!(adapt(Color::LightRed, ColorDepth::Ansi256), Color::LightRed);
        assert_eq!(
            adapt(Color::Indexed(196), ColorDepth::Ansi16),
            Color::LightRed
        );
    }
}

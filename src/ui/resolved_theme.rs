//! The theme with every color parsed once (when the theme loads or changes)
//! and the styles dialogs share, so renderers never parse color strings.

use crate::config::settings::types::ColorDepth;
use crate::config::theme::Theme;
use crate::git::status::StatusKind;
use crate::syntax::SyntaxKind;
use crate::ui::color_depth::adapt;
use crate::ui::theme_apply::parse_color;
use ratatui::style::{Color, Modifier, Style};

macro_rules! resolved_theme {
    ([$($field:ident),* $(,)?] [$($syntax:ident),* $(,)?] [$($ui:ident),* $(,)?]) => {
        /// [`Theme`] colors as Ratatui colors.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct ResolvedTheme {
            $(pub $field: Color,)*
            pub syntax: SyntaxPalette,
            pub ui: UiPalette,
        }

        /// [`crate::config::theme::SyntaxColors`] as Ratatui colors.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct SyntaxPalette {
            $(pub $syntax: Color,)*
        }

        /// [`crate::config::theme::UiColors`] as Ratatui colors.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct UiPalette {
            $(pub $ui: Color,)*
        }

        impl ResolvedTheme {
            pub fn new(theme: &Theme) -> Self {
                Self {
                    $($field: parse_color(&theme.$field),)*
                    syntax: SyntaxPalette {
                        $($syntax: parse_color(&theme.syntax.$syntax),)*
                    },
                    ui: UiPalette {
                        $($ui: parse_color(&theme.ui.$ui),)*
                    },
                }
            }

            /// Every color as a terminal of `depth` draws it.
            pub fn adapted(self, depth: ColorDepth) -> Self {
                let a = |color| adapt(color, depth);
                Self {
                    $($field: a(self.$field),)*
                    syntax: SyntaxPalette {
                        $($syntax: a(self.syntax.$syntax),)*
                    },
                    ui: UiPalette {
                        $($ui: a(self.ui.$ui),)*
                    },
                }
            }
        }
    };
}

crate::with_theme_colors!(resolved_theme);

impl Default for ResolvedTheme {
    fn default() -> Self {
        Self::new(&Theme::default())
    }
}

impl From<&Theme> for ResolvedTheme {
    fn from(theme: &Theme) -> Self {
        Self::new(theme)
    }
}

impl ResolvedTheme {
    /// Selection colors (cursor row, highlighted list rows, focused buttons).
    pub fn selection(&self) -> Style {
        Style::default().bg(self.selection_bg).fg(self.selection_fg)
    }

    /// Background and foreground of a popup list row: the selection colors
    /// on the cursor row, the popup colors elsewhere.
    pub fn row_colors(&self, selected: bool) -> (Color, Color) {
        if selected {
            (self.selection_bg, self.selection_fg)
        } else {
            (self.popup_bg, self.popup_fg)
        }
    }

    /// Popup foreground.
    pub fn popup_fg(&self) -> Style {
        Style::default().fg(self.popup_fg)
    }

    /// Text of syntax class `kind` (editor, viewer).
    pub fn syntax(&self, kind: SyntaxKind) -> Style {
        let p = &self.syntax;
        Style::default().fg(match kind {
            SyntaxKind::Comment => p.comment,
            SyntaxKind::String => p.string,
            SyntaxKind::Keyword => p.keyword,
            SyntaxKind::Constant => p.constant,
            SyntaxKind::Function => p.function,
            SyntaxKind::TypeName => p.type_name,
            SyntaxKind::Operator => p.operator,
            SyntaxKind::Tag => p.tag,
        })
    }

    /// Color of a Git status (panel names, Git panel).
    pub fn git_status(&self, kind: &StatusKind) -> Color {
        let ui = &self.ui;
        match kind {
            StatusKind::Modified => ui.warning,
            StatusKind::Added => ui.success,
            StatusKind::Deleted => ui.danger,
            StatusKind::Untracked => ui.special,
            StatusKind::Renamed => ui.accent,
            StatusKind::Conflicted => ui.error,
        }
    }

    /// A search match inside text (viewer, editor).
    pub fn search_match(&self) -> Style {
        Style::default()
            .bg(self.selection_bg)
            .fg(self.marked_fg)
            .add_modifier(Modifier::BOLD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_color_once() {
        let resolved = ResolvedTheme::new(&Theme::classic_blue());
        assert_eq!(resolved.panel_bg, Color::Rgb(0, 0, 0xAA));
        assert_eq!(resolved.selection_fg, Color::Rgb(0, 0, 0));
        assert_eq!(resolved.syntax.string, Color::Rgb(0x55, 0xFF, 0x55));
        assert_eq!(
            resolved.syntax(SyntaxKind::Comment),
            Style::default().fg(Color::Rgb(0, 0xAA, 0xAA))
        );
        let slate = ResolvedTheme::default();
        let brand = Color::Rgb(0x1A, 0xA4, 0xD7);
        let navy = Color::Rgb(0x0E, 0x17, 0x25);
        assert_eq!(slate.syntax.comment, Color::Rgb(0x6E, 0x83, 0x94));
        assert_eq!(slate.selection(), Style::default().bg(brand).fg(navy));
        // With 16 colors the palette falls back on the nearest ones.
        let few = slate.adapted(ColorDepth::Ansi16);
        assert_eq!(
            (few.selection_bg, few.panel_bg),
            (Color::Cyan, Color::Black)
        );
    }

    #[test]
    fn classic_blue_keeps_the_terminal_colors() {
        let ui = ResolvedTheme::new(&Theme::classic_blue()).ui;
        assert_eq!(
            [ui.accent, ui.danger, ui.success, ui.muted],
            [Color::Cyan, Color::Red, Color::Green, Color::DarkGray]
        );
        assert_eq!((ui.badge_fg, ui.alert_bg), (Color::Black, Color::Black));
        let slate = ResolvedTheme::default().ui;
        assert_eq!(slate.accent, Color::Rgb(0x1A, 0xA4, 0xD7));
    }

    /// Tagged files must read on their background, the cursor bar and
    /// panel text on theirs, and the tag background differ from the panel.
    #[test]
    fn panel_colors_have_contrast() {
        for theme in [Theme::default(), Theme::classic_blue()] {
            let t = ResolvedTheme::new(&theme);
            for (name, fg, bg) in [
                ("marked", t.marked_fg, t.marked_bg),
                ("cursor", t.selection_fg, t.selection_bg),
                ("cursor on a tagged file", t.selection_fg, t.marked_fg),
                ("panel", t.panel_fg, t.panel_bg),
            ] {
                let ratio = contrast(fg, bg);
                assert!(ratio >= 4.5, "{}: {name} is {ratio:.1}:1", theme.name);
            }
            assert_ne!(t.marked_bg, t.panel_bg, "{}", theme.name);
        }
    }

    /// Relative luminance (WCAG) of `color`; named colors as xterm draws
    /// them, `Reset` / `Black` as black.
    fn luminance(color: Color) -> f64 {
        let (r, g, b) = match color {
            Color::Rgb(r, g, b) => (r, g, b),
            Color::White => (0xFF, 0xFF, 0xFF),
            Color::Gray => (0xE5, 0xE5, 0xE5),
            Color::DarkGray => (0x7F, 0x7F, 0x7F),
            Color::Cyan => (0x00, 0xCD, 0xCD),
            Color::LightCyan => (0x00, 0xFF, 0xFF),
            Color::Yellow => (0xCD, 0xCD, 0x00),
            Color::LightYellow => (0xFF, 0xFF, 0x00),
            Color::Green => (0x00, 0xCD, 0x00),
            Color::LightGreen => (0x00, 0xFF, 0x00),
            Color::LightRed => (0xFF, 0x00, 0x00),
            Color::Red => (0xCD, 0x00, 0x00),
            Color::Blue => (0x00, 0x00, 0xEE),
            Color::LightBlue => (0x5C, 0x5C, 0xFF),
            _ => (0, 0, 0),
        };
        let linear = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }

    fn contrast(a: Color, b: Color) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Dialog text, titles (`accent`), hotkeys (`warning`) and states must
    /// read on the dialog background of every built-in theme.
    #[test]
    fn dialog_colors_read_on_the_dialog_background() {
        for theme in [Theme::default(), Theme::classic_blue()] {
            let t = ResolvedTheme::new(&theme);
            for (name, color) in [
                ("popup_fg", t.popup_fg),
                ("accent", t.ui.accent),
                ("warning", t.ui.warning),
                ("error", t.ui.error),
                ("success", t.ui.success),
                ("strong", t.ui.strong),
            ] {
                let ratio = contrast(color, t.popup_bg);
                assert!(
                    ratio >= 4.5,
                    "{}: {name} on popup_bg is {ratio:.1}:1",
                    theme.name
                );
            }
        }
    }

    #[test]
    fn git_statuses_share_one_palette() {
        let theme = ResolvedTheme::default();
        for label in ["M", "A", "D", "?", "R", "!"] {
            let kind = StatusKind::from_label(label).unwrap();
            assert_eq!(kind.label(), label);
        }
        assert_eq!(StatusKind::from_label("x"), None);
        assert_eq!(theme.git_status(&StatusKind::Untracked), theme.ui.special);
        assert_eq!(theme.git_status(&StatusKind::Renamed), theme.ui.accent);
    }
}

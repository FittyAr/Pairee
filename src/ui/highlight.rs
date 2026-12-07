use crate::app::state::Glob;
use crate::fs::FileEntry;
use crate::ui::theme_apply::parse_color;
use ratatui::style::{Color, Style};

use serde::{Deserialize, Serialize};

/// Mask of the rule that colors folders.
const DIR_MASK: &str = "[DIR]";

/// Archives, compressed tarballs under their short names included.
const ARCHIVE_MASK: &str =
    "*.{zip,tar,gz,tgz,bz2,tbz,tbz2,xz,txz,7z,rar,zst,tzst,lz,tlz,lzma,lz4,cab,jar}";

/// The archive mask of earlier releases: it left out `.tgz`, `.tbz2`...
const OLD_ARCHIVE_MASK: &str = "*.{zip,tar,gz,bz2,xz,7z,rar,zst}";

/// A file highlight rule: files matching the glob mask get a specific foreground color.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HighlightRule {
    /// Glob pattern (e.g. "*.rs", "*.{zip,tar}")
    pub mask: String,
    /// Named color string (e.g. "Green", "Yellow", "Red")
    pub color: String,
}

impl HighlightRule {
    pub fn new(mask: impl Into<String>, color: impl Into<String>) -> Self {
        Self {
            mask: mask.into(),
            color: color.into(),
        }
    }
}

/// Returns the built-in default highlight rules.
/// These match the classic NC/Far Manager color scheme.
pub fn default_highlight_rules() -> Vec<HighlightRule> {
    vec![
        // Directories — bright cyan
        HighlightRule::new(DIR_MASK, "LightCyan"),
        // Source code — green
        HighlightRule::new("*.{rs,py,js,ts,c,cpp,h,go,java,kt,rb,swift}", "LightGreen"),
        // Archives — red / magenta
        HighlightRule::new(ARCHIVE_MASK, "LightRed"),
        // Images — yellow
        HighlightRule::new("*.{jpg,jpeg,png,gif,bmp,svg,webp,ico}", "LightYellow"),
        // Documents
        HighlightRule::new("*.{md,txt,pdf,doc,docx,odt}", "White"),
        // Executables
        HighlightRule::new("*.{sh,exe,bat,AppImage}", "LightGreen"),
        // Config / data
        HighlightRule::new("*.{toml,yaml,yml,json,ini,cfg,conf}", "Cyan"),
    ]
}

/// Upgrades rules saved by earlier releases: the default archive rule,
/// still as it was shipped, gets the archive types it left out (`.tgz`,
/// `.tbz2`, `.txz`...). Rules the user edited are left alone.
pub fn upgrade_saved_rules(rules: &mut [HighlightRule]) {
    for rule in rules.iter_mut().filter(|r| r.mask == OLD_ARCHIVE_MASK) {
        rule.mask = ARCHIVE_MASK.to_string();
    }
}

/// Highlight rules with masks expanded and colors parsed once (when the
/// rules change), ready to style every panel row.
#[derive(Debug, Clone)]
pub struct Highlighter {
    dir: Color,
    files: Vec<(Glob, Color)>,
}

impl Highlighter {
    pub fn new(rules: &[HighlightRule]) -> Self {
        let dir = rules
            .iter()
            .find(|r| r.mask == DIR_MASK)
            .map_or(Color::Cyan, |r| parse_color(&r.color));
        let files = rules
            .iter()
            .filter(|r| r.mask != DIR_MASK)
            .map(|r| (Glob::new(&r.mask), parse_color(&r.color)))
            .collect();
        Self { dir, files }
    }

    /// `base` with the foreground of the first rule matching `entry`
    /// (folders always take the `[DIR]` color).
    pub fn style(&self, entry: &FileEntry, base: Style) -> Style {
        if entry.is_dir {
            return base.fg(self.dir);
        }
        self.files
            .iter()
            .find(|(glob, _)| glob.matches(&entry.name, false))
            .map_or(base, |(_, color)| base.fg(*color))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn make_entry(name: &str, is_dir: bool) -> FileEntry {
        FileEntry {
            name: name.to_string(),
            path: PathBuf::from(format!("/tmp/{}", name)),
            is_dir,
            is_symlink: false,
            size: 0,
            modified: None,
            ..Default::default()
        }
    }

    fn style(rules: &[HighlightRule], name: &str, is_dir: bool) -> Style {
        Highlighter::new(rules).style(&make_entry(name, is_dir), Style::default())
    }

    #[test]
    fn test_dir_highlight() {
        let rules = default_highlight_rules();
        assert_eq!(style(&rules, "my_dir", true).fg, Some(Color::LightCyan));
        assert_eq!(style(&[], "my_dir", true).fg, Some(Color::Cyan));
    }

    #[test]
    fn test_rs_file_highlight() {
        let rules = default_highlight_rules();
        assert_eq!(style(&rules, "main.rs", false).fg, Some(Color::LightGreen));
    }

    #[test]
    fn compressed_tarballs_are_archives() {
        let rules = default_highlight_rules();
        for name in [
            "left.tgz", "a.tar.gz", "a.tar.xz", "a.tbz2", "a.txz", "a.7z", "A.ZIP",
        ] {
            assert_eq!(
                style(&rules, name, false).fg,
                Some(Color::LightRed),
                "{name}"
            );
        }
    }

    #[test]
    fn the_old_default_archive_rule_is_upgraded_and_edited_ones_kept() {
        let mut rules = vec![
            HighlightRule::new(OLD_ARCHIVE_MASK, "Magenta"),
            HighlightRule::new("*.{zip,gz}", "Red"),
        ];
        upgrade_saved_rules(&mut rules);
        assert_eq!(rules[0], HighlightRule::new(ARCHIVE_MASK, "Magenta"));
        assert_eq!(rules[1].mask, "*.{zip,gz}");
        assert_eq!(style(&rules, "left.tgz", false).fg, Some(Color::Magenta));
    }

    #[test]
    fn test_unknown_file_falls_back() {
        let rules = default_highlight_rules();
        assert_eq!(style(&rules, "unknown.xyz", false), Style::default());
    }

    #[test]
    fn user_rules_replace_the_defaults() {
        let rules = vec![HighlightRule::new("*.xyz", "Magenta")];
        assert_eq!(style(&rules, "a.XYZ", false).fg, Some(Color::Magenta));
        assert_eq!(style(&rules, "main.rs", false), Style::default());
    }
}

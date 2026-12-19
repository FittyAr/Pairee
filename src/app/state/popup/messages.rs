//! Read-only boxes: error, warning and info messages, the info panel, About and the
//! Help browser.

use super::PopupType;
use std::path::PathBuf;

/// An error message (Esc / Enter dismisses it).
#[derive(Debug, Clone)]
pub struct ErrorMessage(pub String);

/// A notice (Esc / Enter dismisses it).
#[derive(Debug, Clone)]
pub struct InfoMessage(pub String);

/// A warning: something worth reading that did not fail (Esc / Enter
/// dismisses it).
#[derive(Debug, Clone)]
pub struct WarningMessage(pub String);

/// Several lines of information (keymap reports, plugin notices).
#[derive(Debug, Clone)]
pub struct InfoPanel {
    /// Title of the box (" File Information ", " Keymap issues "...).
    pub title: String,
    pub lines: Vec<String>,
}

impl InfoPanel {
    /// The keymap validation report (Settings › Interface › View keymap issues).
    pub fn keymap_issues(lines: Vec<String>) -> Self {
        Self {
            title: crate::config::localization::t("keymap_issues_title"),
            lines,
        }
    }
}

/// The About box.
#[derive(Debug, Clone)]
pub struct About {
    pub scroll_y: usize,
}

/// The Help browser: document list (mode 0) and document reader (mode 1).
#[derive(Debug, Clone)]
pub struct Help {
    /// 0 = list focus, 1 = reader focus.
    pub mode: usize,
    /// Core documents.
    pub docs: Vec<(String, PathBuf)>,
    /// Documents shipped by plugins.
    pub plugin_docs: Vec<(String, PathBuf)>,
    /// 0 = core help, 1 = plugins help.
    pub active_tab: usize,
    pub cursor_idx: usize,
    pub scroll_y: usize,
    pub active_content: Option<String>,
    /// Mark (`<!-- help:name -->`) the reader opens at, until a key or the
    /// wheel scrolls from there (F1 in context).
    pub anchor: Option<String>,
    /// Line of `anchor` in the reader as last drawn (lines depend on the
    /// width, so only drawing knows it).
    pub anchor_line: std::cell::Cell<Option<usize>>,
}

impl Help {
    /// Makes the place the reader was opened at the scroll position, so
    /// scrolling goes on from what is shown.
    pub fn settle_anchor(&mut self) {
        if self.anchor.take().is_some()
            && let Some(line) = self.anchor_line.take()
        {
            self.scroll_y = line;
        }
    }
}

impl PopupType {
    /// An error message box.
    pub fn error(message: impl Into<String>) -> Self {
        Self::Error(ErrorMessage(message.into()))
    }

    /// An info message box.
    pub fn info(message: impl Into<String>) -> Self {
        Self::Info(InfoMessage(message.into()))
    }

    /// A warning message box.
    pub fn warning(message: impl Into<String>) -> Self {
        Self::Warning(WarningMessage(message.into()))
    }
}

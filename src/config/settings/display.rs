//! How the screen is drawn: terminal colors and what it shows besides the
//! files (`color_depth`, `special_file_marks` and `show_last_output` keys of
//! `config.toml`).

use super::types::{ColorDepth, default_true};
use serde::{Deserialize, Serialize};

/// Display options.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    /// How many colors the terminal draws.
    pub color_depth: ColorDepth,
    /// Mark named pipes (`|`), sockets (`=`) and devices (`#`) before
    /// their names, as `ls -F` does.
    #[serde(default = "default_true")]
    pub special_file_marks: bool,
    /// With both panels hidden (`Ctrl+O`), show what the last command
    /// printed, as Far's user screen.
    #[serde(default = "default_true")]
    pub show_last_output: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            color_depth: ColorDepth::default(),
            special_file_marks: true,
            show_last_output: true,
        }
    }
}

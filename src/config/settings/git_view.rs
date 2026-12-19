//! How the Git panel shows the log and a commit (`git_log_refs`,
//! `git_log_graph` and `git_diff_commit_header` keys of `config.toml`).

use super::types::default_true;
use serde::{Deserialize, Serialize};

/// What the Log tab and a commit's diff show besides the essentials.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GitViewSettings {
    /// The log names the branches and tags of each commit.
    #[serde(rename = "git_log_refs", default = "default_true")]
    pub log_refs: bool,
    /// The log draws the commit graph.
    #[serde(rename = "git_log_graph", default)]
    pub log_graph: bool,
    /// A commit's diff starts with its author, date and whole message.
    #[serde(rename = "git_diff_commit_header", default = "default_true")]
    pub commit_header: bool,
}

impl Default for GitViewSettings {
    fn default() -> Self {
        Self {
            log_refs: true,
            log_graph: false,
            commit_header: true,
        }
    }
}

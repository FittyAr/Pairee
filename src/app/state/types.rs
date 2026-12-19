use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivePanel {
    Left,
    Right,
}

impl ActivePanel {
    /// The opposite side.
    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum PanelViewMode {
    /// Filename-only, multi-column (Ctrl+1)
    Brief,
    /// Name + basic attributes (Ctrl+2)
    Medium,
    /// Name + size + date (Ctrl+3)
    #[default]
    Full,
    /// Wide single column (Ctrl+4)
    Wide,
    /// Name + permissions + owner + real size (Ctrl+5)
    Detailed,
    /// Name + descript.ion entry (Ctrl+6)
    Descriptions,
    /// Name + owner/group (Ctrl+7)
    FileOwners,
    /// Name + hardlink count (Ctrl+8)
    FileLinks,
    /// User-configurable columns (Ctrl+9)
    AltFull,
}

impl PanelViewMode {
    /// Every mode in Ctrl+1 … Ctrl+9 order.
    pub const ALL: [Self; 9] = [
        Self::Brief,
        Self::Medium,
        Self::Full,
        Self::Wide,
        Self::Detailed,
        Self::Descriptions,
        Self::FileOwners,
        Self::FileLinks,
        Self::AltFull,
    ];

    /// The mode after this one (wrapping).
    pub fn next(self) -> Self {
        next_of(&Self::ALL, self)
    }

    /// Modes whose columns need per-entry attributes (owner, mode, links),
    /// which the background listing then reads ahead of rendering.
    pub fn needs_attrs(self) -> bool {
        matches!(self, Self::Detailed | Self::FileOwners | Self::FileLinks)
    }
}

pub use crate::fs::list::SortField;

impl SortField {
    /// The field after this one (wrapping).
    pub fn next(self) -> Self {
        next_of(&Self::ALL, self)
    }

    /// Name shown in the sort modes dialog.
    pub fn label(self) -> String {
        crate::config::localization::t(match self {
            Self::Name => "col_name",
            Self::Extension => "col_extension",
            Self::Size => "col_size",
            Self::Date => "col_date",
            Self::Unsorted => "col_unsorted",
            Self::Created => "yazi_sort_creation",
            Self::Accessed => "yazi_sort_access",
            Self::Owner => "yazi_sort_owner",
            Self::Description => "yazi_sort_description",
        })
    }

    /// Letter shown in the panel title.
    pub fn letter(self) -> &'static str {
        match self {
            Self::Name => "N",
            Self::Extension => "X",
            Self::Size => "S",
            Self::Date => "D",
            Self::Unsorted => "U",
            Self::Created => "C",
            Self::Accessed => "A",
            Self::Owner => "O",
            Self::Description => "Z",
        }
    }

    /// The "sort by" action that picks this field.
    pub fn action(self) -> crate::keybindings::Action {
        use crate::keybindings::Action;
        match self {
            Self::Name => Action::SortByName,
            Self::Extension => Action::SortByExtension,
            Self::Size => Action::SortBySize,
            Self::Date => Action::SortByWriteTime,
            Self::Unsorted => Action::SortUnsorted,
            Self::Created => Action::SortByCreationTime,
            Self::Accessed => Action::SortByAccessTime,
            Self::Owner => Action::SortByOwner,
            Self::Description => Action::SortByDescription,
        }
    }

    /// The field a "sort by" action picks.
    pub fn for_action(action: &crate::keybindings::Action) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|field| field.action() == *action)
    }
}

/// The element after `current` in `all`, wrapping to the first.
fn next_of<T: Copy + PartialEq>(all: &[T], current: T) -> T {
    let i = all.iter().position(|x| *x == current).map_or(0, |i| i + 1);
    all[i % all.len()]
}

// File attribute snapshot (cross-platform subset)
#[derive(Debug, Clone)]
pub struct FileAttrsSnapshot {
    /// Where the entry lives (changes are applied through it).
    pub source: crate::fs::vfs::PanelSource,
    pub path: PathBuf,
    pub readonly: bool,
    pub size: u64,
    pub modified: Option<std::time::SystemTime>,
    pub created: Option<std::time::SystemTime>,
    pub accessed: Option<std::time::SystemTime>,
    pub owner: String,
    pub group: Option<String>,
    pub nlinks: u64,
    /// Whether the permission boxes mean something (see `FileAttrs`).
    pub has_mode: bool,
}

// OS Process entry (for TaskList popup)
#[derive(Debug, Clone, Default)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub memory_kb: u64,
    /// Processor time used so far, in clock ticks (Linux).
    pub cpu_ticks: Option<u64>,
    /// Share of one processor used since the list was last read, in percent
    /// (over 100 for a process busy on several); unknown on the first read.
    pub cpu_percent: Option<f32>,
    /// A thread of the operating system's kernel rather than a program.
    pub kernel_thread: bool,
}

// Tree view node
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub depth: usize,
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

impl TreeNode {
    /// The `..` row at the top of a tree: choosing it shows the tree of
    /// `parent`, the folder above the tree's root.
    pub fn parent_row(parent: &Path) -> Self {
        Self {
            depth: 0,
            name: "..".into(),
            path: parent.to_path_buf(),
            is_dir: true,
        }
    }

    pub fn is_parent_row(&self) -> bool {
        self.name == ".."
    }
}

#[derive(Debug, Clone)]
pub enum SelectMode {
    Add,
    Remove,
}

#[derive(Debug, Clone)]
pub enum TreeViewCaller {
    Panel(ActivePanel),
    /// Opened over the Copy / Move dialog: Enter fills its destination.
    TransferPrompt,
}

pub use crate::fs::link::LinkKind;

/// Action approved in GitConfirmAction popup.
#[derive(Debug, Clone)]
pub enum GitConfirmedAction {
    /// `git branch -d`: an unmerged branch is kept and asks for
    /// [`Self::ForceDeleteBranch`].
    DeleteBranch(String),
    /// `git branch -D`: confirmed knowing the branch is not merged.
    ForceDeleteBranch(String),
    DeleteRemoteBranch {
        remote: String,
        branch: String,
    },
    DeleteRemote(String),
    MergeBranch(String),
    RebaseBranch(String),
    /// The stash's commit id (its index may shift before the confirmation).
    StashDrop(String),
    /// The stash's commit id.
    StashPop(String),
    StashClear,
    ResetCommit(String, crate::git::reset::ResetMode),
    DiscardFile(String),
    AbortMerge,
    CherryPick(String),
    Revert(String),
    DeleteTag(String),
}

pub use crate::app::editor::EditorState;

pub use super::terminal::TerminalState;

/// Progress message emitted by a long-running Developer Tools operation
/// (init, lint, package, install, submit) running in the background.
///
/// The UI drains these from `AppState::dev_progress_rx` on every frame and
/// reflects them as a status line and (when available) a determinate
/// progress bar in the Dev Tools console.
#[derive(Debug, Clone)]
pub struct DevProgress {
    /// Human-readable status (already localized by the caller).
    pub status: String,
    /// Current step / file index (for determinate progress).
    pub current: Option<usize>,
    /// Total step / file count (for determinate progress).
    pub total: Option<usize>,
    /// `true` when the operation has finished (success or failure).
    pub done: bool,
    /// Final result text to dump into the dev console on completion.
    pub result: Option<String>,
    /// Error message on failure; the operation has also finished.
    pub error: Option<String>,
}

#[derive(Debug)]
pub enum Screen {
    Panels,
    Viewer(Box<crate::ui::viewer::ViewerState>),
    Editor(Box<EditorState>),
    Terminal(TerminalState),
}

#[derive(Debug, Clone)]
pub enum AdminOpKind {
    MkDir,
    Rename {
        src: std::path::PathBuf,
        target: std::path::PathBuf,
    },
    /// Delete the paths (what a delete job could not remove), shown with
    /// `reason`, the failure the job reported.
    Delete {
        reason: String,
    },
    /// Copy (or move, with `moving`) each `(source, destination)` of
    /// `pairs`, what a copy or move job could not write, shown with
    /// `reason`, the failure the job reported. `dirs` are the destination
    /// folders they go into that are not there yet, with their source
    /// folder, parents first (created with its mode and times).
    Transfer {
        moving: bool,
        pairs: Vec<(std::path::PathBuf, std::path::PathBuf)>,
        dirs: Vec<(std::path::PathBuf, std::path::PathBuf)>,
        reason: String,
    },
    /// Read the folder (the only path) as administrator in tab `tab`,
    /// once sudo has the password.
    List {
        tab: super::tabs::TabId,
    },
    /// Show the file (the only path) in its viewer, read as administrator
    /// once sudo has the password.
    View,
    /// Set the permission bits `mode` on the entry (the only path), what
    /// the Attributes dialog (Ctrl+A) could not. Unix only.
    #[cfg_attr(not(unix), allow(dead_code))]
    Attributes {
        mode: u32,
    },
}

pub use super::popup::{PopupType, Renderable};

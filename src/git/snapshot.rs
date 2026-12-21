//! Everything the Git panel shows, read in one go (runs on a background
//! thread; never call it from the render or input path).

use std::path::{Path, PathBuf};

/// Contents of the Git panel tabs.
#[derive(Debug, Clone, Default)]
pub struct RepoSnapshot {
    /// Root of the working directory.
    pub workdir: PathBuf,
    /// Checked-out branch, `None` when HEAD is detached.
    pub branch: Option<String>,
    pub status: Vec<crate::git::status::GitFileStatus>,
    /// Why the working tree status could not be read (`status` is then
    /// empty, but the repository is not known to be clean).
    pub status_error: Option<String>,
    pub log: Vec<crate::git::log::CommitInfo>,
    /// The branch, tag or commit `log` starts from; `None` for HEAD (also
    /// when the one asked for no longer exists).
    pub log_ref: Option<String>,
    pub branches: Vec<crate::git::branches::BranchInfo>,
    pub stashes: Vec<crate::git::stash::StashInfo>,
    pub tags: Vec<crate::git::tags::TagInfo>,
    /// A merge / cherry-pick / revert / rebase waiting for the user.
    pub operation: Option<crate::git::outcome::PendingOperation>,
}

/// Name of the checked-out branch (also for an unborn branch without
/// commits); `None` when HEAD is detached.
pub fn current_branch(repo: &git2::Repository) -> Option<String> {
    if repo.head_detached().unwrap_or(false) {
        return None;
    }
    if let Ok(head) = repo.head()
        && let Ok(name) = head.shorthand()
    {
        return Some(name.to_string());
    }
    let head_ref = repo.find_reference("HEAD").ok()?;
    let target = head_ref.symbolic_target().ok().flatten()?;
    target.strip_prefix("refs/heads/").map(str::to_string)
}

/// Reads the repository containing `path`, with up to `log_limit` commits
/// of `log_ref` (HEAD when `None` or when it names nothing), in graph order
/// when `graph`. `None` when `path` is not inside a repository.
pub fn load(
    path: &Path,
    (log_limit, graph): (usize, bool),
    log_ref: Option<String>,
) -> Option<RepoSnapshot> {
    let mut repo = crate::git::repo::find_repo(path)?;
    let (status, status_error) = match crate::git::status::get_status(&repo) {
        Ok(status) => (status, None),
        Err(e) => {
            log::warn!("Reading the Git status of {} failed: {e}", path.display());
            (Vec::new(), Some(e.message().to_string()))
        }
    };
    let read =
        |start: Option<&str>| crate::git::log::get_log_from(&repo, start, 0, (log_limit, graph));
    let (log, log_ref) = match log_ref.as_deref().and_then(|name| read(Some(name))) {
        Some(log) => (log, log_ref),
        None => (read(None).unwrap_or_default(), None),
    };
    Some(RepoSnapshot {
        workdir: repo.workdir().unwrap_or(path).to_path_buf(),
        branch: current_branch(&repo),
        status,
        status_error,
        log,
        log_ref,
        branches: crate::git::branches::get_branches(&repo),
        stashes: crate::git::stash::list_stashes(&mut repo).unwrap_or_default(),
        tags: crate::git::tags::list_tags(&repo).unwrap_or_default(),
        operation: crate::git::outcome::PendingOperation::of(&repo),
    })
}

/// The `limit` commits of `log_ref` (HEAD when `None`) after the first
/// `skip` ones (log paging), in graph order when `graph`.
pub fn load_log_page(
    path: &Path,
    log_ref: Option<&str>,
    skip: usize,
    (limit, graph): (usize, bool),
) -> Vec<crate::git::log::CommitInfo> {
    crate::git::repo::find_repo(path)
        .and_then(|repo| crate::git::log::get_log_from(&repo, log_ref, skip, (limit, graph)))
        .unwrap_or_default()
}

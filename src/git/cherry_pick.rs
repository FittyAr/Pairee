use crate::git::outcome::{Outcome, commit_or_conflicts, ensure_ready, prepared_message};
use crate::git::signature::Identity;

/// Cherry-picks a commit onto the current branch, like `git cherry-pick`:
/// a clean result is committed with the original message and author;
/// conflicts leave the cherry-pick in progress for the user to resolve and
/// commit (or abort). The new commit is committed by `identity`.
pub fn cherry_pick(
    repo: &git2::Repository,
    commit_hash: &str,
    identity: &Identity,
) -> anyhow::Result<Outcome> {
    let commit = repo.revparse_single(commit_hash)?.peel_to_commit()?;
    ensure_ready(repo)?;
    repo.cherrypick(&commit, None)
        .map_err(crate::git::worktree::local_changes_error)?;
    let message = prepared_message(repo, commit.message().unwrap_or_default());
    commit_or_conflicts(repo, &message, Some(&commit.author()), identity)
}

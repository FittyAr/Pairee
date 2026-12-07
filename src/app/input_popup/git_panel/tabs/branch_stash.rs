//! Key action handlers for the Branches and Stash tabs of the Git panel.
//!
//! Repository work runs in the background (`app::git_local`); the handlers
//! only pick the entry under the cursor and open dialogs.

use crate::app::git_local::GitContext;
use crate::app::input_popup::git_new_popups::{open_confirm, open_diff, open_name_prompt};
use crate::app::state::popup::{GitConfirmCheckoutState, GitNameAction, GitRemoteManageState};
use crate::app::state::{AppState, GitConfirmedAction, PopupType};
use crate::config::localization::t;
use crate::git::branches::BranchInfo;
use crate::git::stash::StashInfo;
use crossterm::event::KeyCode;
use std::path::Path;

pub fn handle_branch_tab(
    state: &mut AppState,
    code: KeyCode,
    repo_path: &Path,
    branch_entries: &[BranchInfo],
    cursor_idx: usize,
    current_branch: &str,
) -> bool {
    let branch = branch_entries.get(cursor_idx);
    match code {
        KeyCode::Char('n' | 'N') => open_name_prompt(
            state,
            repo_path,
            GitNameAction::CreateBranch {
                start_point: "HEAD".to_string(),
            },
        ),
        KeyCode::Char('d' | 'D') | KeyCode::Delete => {
            if let Some(branch) = branch {
                confirm_delete_branch(state, repo_path, branch);
            }
        }
        KeyCode::Char('r') => {
            if let Some(branch) = branch.filter(|b| !b.is_remote()) {
                let old_name = branch.name.clone();
                open_name_prompt(state, repo_path, GitNameAction::RenameBranch { old_name });
            }
        }
        KeyCode::Char('R') => open_remote_manager(state, repo_path),
        KeyCode::Char('m' | 'M') => {
            if let Some(branch) = branch.filter(|b| !b.is_current) {
                let msg = t("git_confirm_merge_branch")
                    .replace("{source}", &branch.name)
                    .replace("{target}", current_branch);
                let action = GitConfirmedAction::MergeBranch(branch.name.clone());
                open_confirm(state, repo_path, msg, action);
            }
        }
        KeyCode::Char('b' | 'B') => {
            if let Some(branch) = branch.filter(|b| !b.is_current) {
                let msg = t("git_confirm_rebase")
                    .replace("{current}", current_branch)
                    .replace("{onto}", &branch.name);
                let action = GitConfirmedAction::RebaseBranch(branch.name.clone());
                open_confirm(state, repo_path, msg, action);
            }
        }
        KeyCode::Enter => {
            if let Some(branch) = branch {
                open_checkout(state, repo_path, branch.name.clone(), true);
            }
        }
        // The log of another branch, to look at or cherry-pick from.
        KeyCode::Char('v' | 'V') => {
            if let Some(branch) = branch {
                let log_ref = (!branch.is_current).then(|| branch.name.clone());
                state.show_git_log_of(repo_path, log_ref);
            }
        }
        _ => return false,
    }
    true
}

/// Opens the checkout confirmation of `target` over the Git panel.
pub fn open_checkout(state: &mut AppState, repo_path: &Path, target: String, is_branch: bool) {
    state.dialogs.push(GitConfirmCheckoutState {
        target,
        is_branch,
        repo_path: repo_path.to_path_buf(),
    });
}

/// Asks to delete a local branch, or a remote one (`remote/branch`); the
/// checked-out branch cannot be deleted.
fn confirm_delete_branch(state: &mut AppState, repo_path: &Path, branch: &BranchInfo) {
    if branch.is_current {
        state.dialogs.push(PopupType::error(t(
            "git_error_cannot_delete_current_branch",
        )));
        return;
    }
    let (msg, action) = if let Some(remote) = &branch.remote {
        let Some(name) = crate::git::remote::branch_of_remote(remote, &branch.name) else {
            return;
        };
        let msg = t("git_confirm_delete_remote_branch")
            .replace("{remote}", remote)
            .replace("{branch}", name);
        let action = GitConfirmedAction::DeleteRemoteBranch {
            remote: remote.to_string(),
            branch: name.to_string(),
        };
        (msg, action)
    } else {
        let msg = t("git_confirm_delete_branch").replace("{}", &branch.name);
        (msg, GitConfirmedAction::DeleteBranch(branch.name.clone()))
    };
    open_confirm(state, repo_path, msg, action);
}

/// Lists the remotes in the background and opens the remote manager.
fn open_remote_manager(state: &mut AppState, repo_path: &Path) {
    let repo_path_buf = repo_path.to_path_buf();
    state.run_git_local(
        repo_path,
        |repo| Ok(crate::git::remote::list_remotes(repo).unwrap_or_default()),
        move |state, remotes| {
            state.dialogs.push(GitRemoteManageState {
                repo_path: repo_path_buf,
                remotes,
                selected_idx: 0,
            });
        },
    );
}

/// Asks to run `action` on the stash at `index` (message key with `{}`).
fn confirm_on_stash(
    state: &mut AppState,
    repo_path: &Path,
    index: usize,
    key: &str,
    action: GitConfirmedAction,
) {
    let msg = t(key).replace("{}", &index.to_string());
    open_confirm(state, repo_path, msg, action);
}

/// Applies the stash `oid` in the background, then reports success over
/// the refreshed panel.
fn apply_stash(state: &mut AppState, repo_path: &Path, oid: String) {
    let reload = repo_path.to_path_buf();
    state.run_git_local(
        repo_path,
        move |repo| crate::git::stash::stash_apply(repo, &oid).ctx("git_error_stash_apply_failed"),
        move |state, ()| {
            state.reload_git_panel(&reload);
            state
                .dialogs
                .push(PopupType::info(t("git_operation_success")));
        },
    );
}

pub fn handle_stash_tab(
    state: &mut AppState,
    code: KeyCode,
    repo_path: &Path,
    stash_entries: &[StashInfo],
    cursor_idx: usize,
) -> bool {
    let stash = stash_entries.get(cursor_idx);
    match (code, stash) {
        (KeyCode::Char('a' | 'A') | KeyCode::Enter, Some(stash)) => {
            apply_stash(state, repo_path, stash.oid.clone())
        }
        (KeyCode::Char('p' | 'P'), Some(stash)) => confirm_on_stash(
            state,
            repo_path,
            stash.index,
            "git_confirm_stash_pop",
            GitConfirmedAction::StashPop(stash.oid.clone()),
        ),
        (KeyCode::Char('d' | 'D'), Some(stash)) => {
            let (oid, label) = (stash.oid.clone(), format!("stash@{{{}}}", stash.index));
            open_diff(state, repo_path, None, Some(label), move |r| {
                crate::git::diff::get_stash_diff(r, &oid)
            });
        }
        (KeyCode::Delete | KeyCode::Char('x' | 'X'), Some(stash)) => confirm_on_stash(
            state,
            repo_path,
            stash.index,
            "git_confirm_stash_drop",
            GitConfirmedAction::StashDrop(stash.oid.clone()),
        ),
        (KeyCode::Char('C'), Some(_)) => open_confirm(
            state,
            repo_path,
            t("git_confirm_stash_clear"),
            GitConfirmedAction::StashClear,
        ),
        (
            KeyCode::Char('a' | 'A' | 'p' | 'P' | 'd' | 'D' | 'x' | 'X' | 'C')
            | KeyCode::Enter
            | KeyCode::Delete,
            None,
        ) => {}
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_prompt_starts_with_the_name_field_focused() {
        let mut state = AppState::new(".".into(), ".".into());
        state.dialogs.replace(PopupType::info("panel"));
        let branches = [BranchInfo {
            name: "feature".into(),
            is_current: false,
            remote: None,
            ahead: 0,
            behind: 0,
        }];
        assert!(handle_branch_tab(
            &mut state,
            KeyCode::Char('r'),
            Path::new("."),
            &branches,
            0,
            "main",
        ));
        match state.dialogs.top() {
            Some(PopupType::GitNamePrompt(p)) => {
                assert_eq!(p.cursor_idx, 0);
                assert_eq!(p.input, "feature");
                assert!(matches!(p.action, GitNameAction::RenameBranch { .. }));
            }
            other => panic!("expected rename prompt, got {other:?}"),
        }
    }
}

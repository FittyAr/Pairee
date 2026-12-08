use crate::app::context::AppContext;
use crate::app::state::popup::{ConfirmDelete, ConfirmRetryAsAdmin};
use crate::app::state::{AdminOpKind, AppState, DialogStack, PopupType};
use crate::app::transfer_submit::submit_simple;
use crate::config::localization::t;
use crate::fs::transfer::job::{FailedFile, TransferJob, TransferOperation};
use crate::fs::transfer::options::TransferOptions;
use std::path::PathBuf;

fn is_non_empty_dir(path: &std::path::Path) -> bool {
    if path.is_dir() {
        if let Ok(mut entries) = std::fs::read_dir(path) {
            entries.next().is_some()
        } else {
            false
        }
    } else {
        false
    }
}

/// Where deleted items go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteMode {
    /// As the "Delete to Recycle Bin" setting says (`delete`, F8).
    Configured,
    /// Always the recycle bin (`trash`).
    Trash,
    /// Never the recycle bin (`delete_permanent`).
    Permanent,
}

impl DeleteMode {
    fn to_trash(self, context: &AppContext) -> bool {
        match self {
            Self::Configured => context.config.settings.delete_to_recycle_bin,
            Self::Trash => true,
            Self::Permanent => false,
        }
    }
}

/// Deletes the targeted items of the active panel.
pub fn handle(state: &mut AppState, context: &mut AppContext, mode: DeleteMode) -> bool {
    let targets = state.get_active_panel().get_targeted_paths();
    request(state, context, targets, false, mode);
    true
}

/// Whether `path` is a folder (not a link to one): from the panel's
/// listing, else (local paths listed elsewhere) from the disk.
fn is_folder(panel: &crate::app::state::PanelState, path: &std::path::Path, remote: bool) -> bool {
    match panel.entries.iter().find(|e| e.path == path) {
        Some(entry) => entry.is_dir && !entry.is_symlink,
        None if remote => false,
        None => std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()),
    }
}

/// Deletes `targets` (items of the active panel's filesystem), asking first
/// when the confirmation settings say so. With `over_dialog` the confirmation
/// opens on top of the current dialog, which comes back afterwards.
///
/// A non-local source has no recycle bin: an explicit "trash" is refused,
/// and "Delete to Recycle Bin" does not apply there (the question says the
/// deletion is permanent).
pub fn request(
    state: &mut AppState,
    context: &AppContext,
    targets: Vec<PathBuf>,
    over_dialog: bool,
    mode: DeleteMode,
) {
    if targets.is_empty() {
        return;
    }
    let active_panel = state.get_active_panel();
    let is_remote = !active_panel.source.is_local();
    if is_remote && mode == DeleteMode::Trash {
        let message = crate::config::localization::t("trash_unsupported");
        if over_dialog {
            state.dialogs.push(PopupType::info(message));
        } else {
            state.dialogs.replace(PopupType::info(message));
        }
        return;
    }
    let to_trash = mode.to_trash(context) && !is_remote;
    let show_prompt = context.config.settings.confirmations.confirm_delete
        || (context
            .config
            .settings
            .confirmations
            .confirm_delete_non_empty_folders
            && targets.iter().any(|p| {
                if is_remote {
                    // Not listed (disk usage, duplicates): may be a folder.
                    !active_panel
                        .entries
                        .iter()
                        .any(|e| &e.path == p && !e.is_dir)
                } else {
                    is_non_empty_dir(p)
                }
            }));

    if show_prompt {
        let folders = targets
            .iter()
            .filter(|p| is_folder(active_panel, p, is_remote))
            .count();
        let confirm = PopupType::ConfirmDelete(ConfirmDelete {
            paths: targets,
            cursor_idx: 0,
            to_trash,
            folders,
        });
        if over_dialog {
            state.dialogs.push(confirm);
        } else {
            state.dialogs.replace(confirm);
        }
    } else {
        submit_delete(state, context, targets, to_trash);
    }
}

/// Queues the deletion of `targets` from the active panel's source, then
/// clears its selection and rereads the panels.
pub fn submit_delete(
    state: &mut AppState,
    context: &AppContext,
    targets: Vec<PathBuf>,
    to_trash: bool,
) {
    let remote = state.get_active_panel().source.remote().cloned();
    let options = TransferOptions {
        delete_to_recycle_bin: to_trash,
        ..Default::default()
    };
    submit_keeping_dialogs(state, TransferOperation::Delete, targets, options, remote);
    after_delete_submitted(state, context);
}

/// Clears the active panel's selection and rereads both panels.
pub fn after_delete_submitted(state: &mut AppState, context: &AppContext) {
    state.get_active_panel_mut().clear_selection();
    state.refresh_both_panels(context.config.settings.show_hidden);
}

/// Queues a delete or wipe job. Submitting a job closes every dialog; the
/// ones that were open (e.g. the disk usage view) are put back afterwards.
pub fn submit_keeping_dialogs(
    state: &mut AppState,
    operation: TransferOperation,
    paths: Vec<PathBuf>,
    options: TransferOptions,
    remote: Option<crate::fs::remote::RemoteConn>,
) {
    let open = std::mem::replace(&mut state.dialogs, DialogStack::new());
    submit_simple(
        state,
        operation,
        paths,
        PathBuf::new(),
        options,
        remote,
        None,
    );
    if !open.is_empty() {
        state.dialogs = open;
    }
}

/// What the user sees when `job` ends with `failed` items: the count, the
/// first refused path and its reason. A permanent local delete, copy or
/// move that the system refused for lack of permission offers to repeat
/// what is left with administrator rights (unless Pairee already has
/// them); everything else shows the reason.
pub fn failure_popup(job: &TransferJob, failed: &[FailedFile]) -> Option<PopupType> {
    let message = failure_message(job.operation, failed)?;
    let retry = match job.operation {
        TransferOperation::Delete => delete_retry(job, failed, &message),
        TransferOperation::Copy | TransferOperation::Move => transfer_retry(job, failed, &message),
        _ => None,
    };
    Some(match retry {
        Some(retry) => PopupType::ConfirmRetryAsAdmin(retry),
        None => PopupType::error(message),
    })
}

/// The elevated retry of a refused permanent delete: the sources still
/// there, each deleted whole by the elevated helper.
fn delete_retry(
    job: &TransferJob,
    failed: &[FailedFile],
    message: &str,
) -> Option<ConfirmRetryAsAdmin> {
    if !may_retry_as_admin(job, failed) {
        return None;
    }
    let paths: Vec<PathBuf> = job
        .sources
        .iter()
        .filter(|p| crate::fs::stamp::entry_exists(p))
        .cloned()
        .collect();
    (!paths.is_empty()).then(|| ConfirmRetryAsAdmin {
        paths,
        op_kind: AdminOpKind::Delete {
            reason: message.to_string(),
        },
    })
}

/// The elevated retry of a local copy or move: each file the system
/// refused, copied (or moved) by the elevated helper to where it was
/// going. Files that failed for other reasons are not repeated, nor are
/// sources this user may not read: root would copy them into the user's
/// folders as files the user cannot read either.
fn transfer_retry(
    job: &TransferJob,
    failed: &[FailedFile],
    message: &str,
) -> Option<ConfirmRetryAsAdmin> {
    use crate::fs::archive::split_archive_path;
    if job.remote.is_some() || crate::fs::is_elevated() {
        return None;
    }
    let pairs: Vec<(PathBuf, PathBuf)> = failed
        .iter()
        .filter(|f| f.denied && !f.dst.as_os_str().is_empty())
        // Archives are written by Pairee's own backends, not the helper.
        .filter(|f| split_archive_path(&f.src).is_none() && split_archive_path(&f.dst).is_none())
        .filter(|f| std::fs::File::open(&f.src).is_ok())
        .map(|f| (f.src.clone(), f.dst.clone()))
        .collect();
    if pairs.is_empty() {
        return None;
    }
    Some(ConfirmRetryAsAdmin {
        paths: pairs.iter().map(|(src, _)| src.clone()).collect(),
        op_kind: AdminOpKind::Transfer {
            moving: job.operation == TransferOperation::Move,
            dirs: missing_dirs(&job.sources, &pairs),
            pairs,
            reason: message.to_string(),
        },
    })
}

/// The destination folders the files of `pairs` go into that are not
/// there yet, each with the source folder it stands for, parents first:
/// the folders of `sources` (and below them) that the refused job could
/// not create. The elevated helper creates them and gives them the mode
/// and times of their source, as the job does with the folders it makes.
fn missing_dirs(sources: &[PathBuf], pairs: &[(PathBuf, PathBuf)]) -> Vec<(PathBuf, PathBuf)> {
    let mut dirs: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (src, dst) in pairs {
        let mut chain = Vec::new();
        let (mut src, mut dst) = (src.parent(), dst.parent());
        while let (Some(s), Some(d)) = (src, dst) {
            let copied = sources.iter().any(|root| s.starts_with(root));
            if !copied || d.as_os_str().is_empty() || d.exists() {
                break;
            }
            chain.push((s.to_path_buf(), d.to_path_buf()));
            (src, dst) = (s.parent(), d.parent());
        }
        for dir in chain.into_iter().rev() {
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// "N items could not be deleted (transferred). First: path: reason",
/// naming the first refused permission when there is one, and the path
/// that refused it (the destination when a copy could not be written).
fn failure_message(operation: TransferOperation, failed: &[FailedFile]) -> Option<String> {
    let first = failed.iter().find(|f| f.denied).or(failed.first())?;
    let key = match operation {
        TransferOperation::Delete | TransferOperation::Wipe => "delete_items_failed",
        _ => "transfer_files_failed",
    };
    Some(
        t(key)
            .replacen("{}", &failed.len().to_string(), 1)
            .replacen("{}", &first.refused_path().to_string_lossy(), 1)
            .replacen("{}", &first.error, 1),
    )
}

/// A permanent delete on the local disk that the system refused for lack
/// of permission, run without administrator rights.
fn may_retry_as_admin(job: &TransferJob, failed: &[FailedFile]) -> bool {
    job.operation == TransferOperation::Delete
        && !job.options.delete_to_recycle_bin
        && job.remote.is_none()
        && failed.iter().any(|f| f.denied)
        && !crate::fs::is_elevated()
}

#[cfg(test)]
mod tests {
    use super::missing_dirs;

    /// QD-07: the elevated retry of refused files names the destination
    /// folders that are not there yet, with their source, parents first,
    /// once each; never the destination itself nor folders already there.
    #[test]
    fn the_retry_names_the_folders_the_job_could_not_create() {
        let dir = tempfile::tempdir().unwrap();
        let panel = dir.path().join("panel");
        let private = panel.join("private");
        let target = dir.path().join("target");
        std::fs::create_dir(&target).unwrap();
        let copy = target.join("private");
        let pairs = vec![
            (private.join("a.txt"), copy.join("a.txt")),
            (
                private.join("sub").join("b.txt"),
                copy.join("sub").join("b.txt"),
            ),
            (panel.join("loose.txt"), target.join("loose.txt")),
        ];
        let sources = vec![private.clone(), panel.join("loose.txt")];
        assert_eq!(
            missing_dirs(&sources, &pairs),
            vec![
                (private.clone(), copy.clone()),
                (private.join("sub"), copy.join("sub")),
            ]
        );

        // A folder already there is left alone (and so are its parents).
        std::fs::create_dir(&copy).unwrap();
        assert_eq!(
            missing_dirs(&sources, &pairs),
            vec![(private.join("sub"), copy.join("sub"))]
        );
    }
}

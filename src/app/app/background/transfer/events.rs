use crate::app::context::AppContext;
use crate::app::state::popup::{ErrorMessage, TransferPanel};
use crate::app::state::types::PopupType;
use crate::app::state::{AppState, TransferUIState};
use crate::config::localization::t;
use crate::fs::transfer::events::TransferEvent;
use crate::fs::transfer::job::{TransferJob, TransferOperation, TransferResults};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// UI follow-ups collected while draining transfer events.
#[derive(Default)]
pub struct EventEffects {
    /// Output lines (`Some`) or end of output (`None`) for terminal screens.
    pub term_forwards: Vec<(Uuid, Option<String>)>,
    pub refresh_needed: bool,
    /// Jobs that ended, with the final results of the completed ones.
    pub finished: Vec<(Uuid, Option<TransferResults>)>,
    /// The queue finished with "close the application" as post action.
    pub quit: bool,
    /// A job ended or stopped on a conflict: the panel, the bar or a
    /// dialog changed outside the rate-limited progress repaints (which
    /// stop once nothing runs).
    pub repaint: bool,
}

pub fn handle_transfer_event(
    event: TransferEvent,
    state: &mut AppState,
    context: &AppContext,
    effects: &mut EventEffects,
) {
    let Some(transfer) = state.transfer.as_mut() else {
        return;
    };
    let job_id = event.job_id();
    transfer.engine.queue.update_job(job_id, |job| {
        crate::fs::transfer::job_log::apply_event(job, &event)
    });

    effects.repaint |= matches!(
        event,
        TransferEvent::JobCompleted { .. }
            | TransferEvent::JobFailed { .. }
            | TransferEvent::ConflictDetected { .. }
    );
    match event {
        TransferEvent::CommandOutput { line, .. } => {
            effects.term_forwards.push((job_id, Some(line)))
        }
        TransferEvent::SpeedUpdate {
            bytes_per_second,
            eta_seconds,
            ..
        } => transfer.speed_info = (bytes_per_second, eta_seconds),
        TransferEvent::JobCompleted { results, .. } => {
            effects.term_forwards.push((job_id, None));
            effects.refresh_needed = true;
            if context.config.settings.transfer.auto_report {
                save_report(transfer, context, job_id, &results);
            }
            let job = transfer.engine.queue.get(job_id);
            if let Some(job) = &job {
                untag_transferred(state, job, &results);
            }
            let failure = job.and_then(|job| {
                crate::app::actions::fs_ops::delete::failure_popup(&job, &results.failed_files)
            });
            match failure {
                // Refused for lack of permission: repeated as administrator
                // (at once with "admin for modification" on, else if wanted).
                Some(PopupType::ConfirmRetryAsAdmin(retry)) => {
                    crate::app::input_popup::confirm_dialogs::offer_elevation(
                        state, context, retry,
                    );
                }
                Some(popup) => show_failure(state, popup),
                // Nothing failed, but the job left out what the user did
                // not ask to skip: it is not a plain success.
                None => match left_out_notice(&results) {
                    Some(notice) => state.dialogs.replace(PopupType::warning(notice)),
                    None if context.config.settings.transfer.close_panel_when_done => {
                        close_panel_when_idle(state);
                    }
                    None => {}
                },
            }
            let Some(transfer) = state.transfer.as_mut() else {
                return;
            };
            // Where the job wrote: the drive an "eject" post-action ejects.
            let destination = results.completed_files.last().map(|f| f.dst.clone());
            effects.finished.push((job_id, Some(results)));
            use crate::fs::transfer::post_action::{PostAction, execute_post_action};
            if transfer.engine.queue.pending_count() == 0 {
                match transfer.post_action.clone() {
                    PostAction::None => {}
                    // Quit through the event loop (terminal restored, session
                    // saved, unsaved editors kept), never `process::exit`.
                    PostAction::CloseApp => effects.quit = true,
                    action => {
                        let _ = execute_post_action(action, destination.as_deref());
                    }
                }
            }
        }
        TransferEvent::JobFailed { error, .. } => {
            effects.finished.push((job_id, None));
            effects.term_forwards.push((job_id, None));
            effects.refresh_needed = true;
            // The panel bar is gone once nothing runs: without this the
            // job would end without a word.
            if error != t("transfer_job_cancelled") {
                show_failure(state, PopupType::error(error));
            }
        }
        TransferEvent::ConflictDetected { file, conflict, .. } => {
            transfer.active_conflict_info = Some((job_id, file, conflict));
            transfer.view_mode = crate::app::state::TransferViewMode::Expanded;
            // The inspector shows the job that asks, not the one selected.
            let jobs = transfer.engine.queue.get_all();
            if let Some(idx) = jobs.iter().position(|j| j.id == job_id)
                && idx != transfer.queue_cursor
            {
                transfer.queue_cursor = idx;
                transfer.file_list_cursor = 0;
            }
            state
                .dialogs
                .replace(crate::app::state::types::PopupType::TransferPanel(
                    TransferPanel,
                ));
            effects.refresh_needed = true;
        }
        _ => {}
    }
}

/// Folds the expanded Transfer Engine back into its bar once every job
/// has ended (`transfer_close_panel_when_done`).
fn close_panel_when_idle(state: &mut AppState) {
    use crate::app::state::TransferViewMode;
    let Some(transfer) = state.transfer.as_mut() else {
        return;
    };
    let idle = transfer
        .engine
        .queue
        .get_all()
        .iter()
        .all(TransferJob::is_terminal);
    if idle && transfer.view_mode == TransferViewMode::Expanded {
        transfer.view_mode = TransferViewMode::Minimized;
        state.dialogs.remove_all::<TransferPanel>();
    }
}

/// Untags, in the panels that list them, the sources a copy or move
/// transferred whole: nothing in them failed or was skipped. The others
/// stay tagged, so the user sees what is left, as in Far and mc.
fn untag_transferred(state: &mut AppState, job: &TransferJob, results: &TransferResults) {
    if !matches!(
        job.operation,
        TransferOperation::Copy | TransferOperation::Move
    ) {
        return;
    }
    let left: Vec<&Path> = (results.failed_files.iter().map(|f| f.src.as_path()))
        .chain(results.skipped_files.iter().map(|f| f.src.as_path()))
        .collect();
    let done: Vec<&PathBuf> = job
        .sources
        .iter()
        .filter(|src| !left.iter().any(|p| p.starts_with(src)))
        .collect();
    // Panels on the same side of the transfer: the local disk (or an
    // archive on it), or the server the files came from.
    let server = |conn: Option<&crate::fs::remote::RemoteConn>| conn.map(|c| c.id());
    let from = server(job.remote.as_ref().and_then(|r| r.src.as_ref()));
    for (_, tab) in state.panels.all_tabs_mut() {
        if server(tab.panel.source.remote()) != from {
            continue;
        }
        for src in &done {
            tab.panel.unmark_path(src);
        }
    }
}

/// The warning shown when a job ends having left out entries the user did
/// not ask to skip (links that cannot be made at the destination...): how
/// many, the first one and why. `None` when there are none.
fn left_out_notice(results: &TransferResults) -> Option<String> {
    let mut unasked = results.skipped_files.iter().filter(|s| s.unasked);
    let first = unasked.next()?;
    Some(
        t("transfer_items_left_out")
            .replacen("{}", &(unasked.count() + 1).to_string(), 1)
            .replacen("{}", &first.src.to_string_lossy(), 1)
            .replacen("{}", &first.reason, 1),
    )
}

/// Shows why a job failed, once (a failure can be reported twice).
fn show_failure(state: &mut AppState, popup: PopupType) {
    let shown = match &popup {
        PopupType::Error(ErrorMessage(message)) => state
            .dialogs
            .iter()
            .any(|d| matches!(d, PopupType::Error(ErrorMessage(text)) if text == message)),
        _ => false,
    };
    if !shown {
        state.dialogs.replace(popup);
    }
}

/// Writes the CSV / HTML report next to the first copied file.
fn save_report(
    transfer: &TransferUIState,
    context: &AppContext,
    job_id: Uuid,
    results: &TransferResults,
) {
    let format = &context.config.settings.transfer.report_format;
    let content = if format == "csv" {
        crate::fs::transfer::report::generate_csv_report(results)
    } else {
        crate::fs::transfer::report::generate_html_report(results, &format!("Job {}", job_id))
    };
    // The nearest folder on disk: a file copied into an archive has its
    // archive's folder.
    let dest_dir = results
        .completed_files
        .first()
        .and_then(|f| f.dst.ancestors().skip(1).find(|p| p.is_dir()))
        .unwrap_or(std::path::Path::new("."));
    if let Ok(report_path) = crate::fs::transfer::report::save_report(&content, format, dest_dir) {
        transfer.engine.queue.update_job(job_id, |job| {
            job.log_lines.push(format!(
                "Saved report to: {}",
                report_path.to_string_lossy()
            ));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::popup::WarningMessage;
    use crate::config::AppConfig;
    use crate::fs::transfer::job::{SkippedFile, TransferJob, TransferOperation};
    use std::path::PathBuf;

    fn skipped(name: &str, unasked: bool) -> SkippedFile {
        SkippedFile {
            src: PathBuf::from(name),
            reason: format!("why {name}"),
            unasked,
        }
    }

    /// QB-01: a job that left out what the user did not ask to skip ends
    /// with a warning naming how many and the first; skips the user chose
    /// (a conflict answer) end without one.
    #[tokio::test]
    async fn a_job_that_left_entries_out_says_so() {
        let mut state = AppState::new(".".into(), ".".into());
        let context = AppContext::new(AppConfig::default());
        crate::app::transfer_submit::ensure_transfer_ui(&mut state);
        let job = TransferJob::new(
            TransferOperation::Copy,
            Vec::new(),
            Default::default(),
            Default::default(),
        );
        let job_id = job.id;
        state.transfer.as_mut().unwrap().engine.queue.enqueue(job);
        let complete = |state: &mut AppState, skipped_files| {
            let results = TransferResults {
                skipped_files,
                ..Default::default()
            };
            let event = TransferEvent::JobCompleted { job_id, results };
            handle_transfer_event(event, state, &context, &mut EventEffects::default());
        };

        complete(&mut state, vec![skipped("asked", false)]);
        assert!(state.dialogs.top().is_none());

        complete(
            &mut state,
            vec![
                skipped("asked", false),
                skipped("link", true),
                skipped("other", true),
            ],
        );
        let want = t("transfer_items_left_out")
            .replacen("{}", "2", 1)
            .replacen("{}", "link", 1)
            .replacen("{}", "why link", 1);
        match state.dialogs.top() {
            Some(PopupType::Warning(WarningMessage(text))) => assert_eq!(text, &want),
            other => panic!("warning expected, got {other:?}"),
        }
    }

    /// A finished copy untags the sources it transferred whole; a folder
    /// with a file that failed and an entry that was skipped stay tagged.
    #[test]
    fn a_finished_copy_untags_only_what_it_transferred() {
        use crate::fs::FileEntry;
        let mut state = AppState::new(".".into(), ".".into());
        let paths: Vec<PathBuf> = ["/src/done", "/src/dir", "/src/skipped", "/src/other"]
            .into_iter()
            .map(PathBuf::from)
            .collect();
        let panel = state.get_active_panel_mut();
        panel.entries = paths
            .iter()
            .map(|path| FileEntry {
                name: path.file_name().unwrap().to_string_lossy().into_owned(),
                path: path.clone(),
                ..Default::default()
            })
            .collect();
        for idx in 0..paths.len() {
            panel.set_selected(idx, true);
        }
        // "/src/other" is tagged but not part of the job.
        let job = TransferJob::new(
            TransferOperation::Copy,
            paths[..3].to_vec(),
            PathBuf::from("/dst"),
            Default::default(),
        );
        let results = TransferResults {
            failed_files: vec![crate::fs::transfer::control::failed(
                &paths[1].join("inner.txt"),
                PathBuf::from("/dst/dir/inner.txt"),
                "no".into(),
            )],
            skipped_files: vec![skipped("/src/skipped", false)],
            ..Default::default()
        };
        untag_transferred(&mut state, &job, &results);
        let panel = state.get_active_panel();
        assert_eq!(panel.selection_order, paths[1..].to_vec());

        // A delete is not a copy: its sources are untagged elsewhere.
        let mut job = job;
        job.operation = TransferOperation::Delete;
        untag_transferred(&mut state, &job, &TransferResults::default());
        assert_eq!(state.get_active_panel().selected_paths.len(), 3);
    }
}

//! App-side facade to enqueue transfer jobs on the engine: it owns the
//! transfer UI state on [`AppState`]; the jobs themselves are plain data
//! built by [`crate::fs::transfer::job`].

use crate::app::state::types::{Screen, TerminalState};
use crate::app::state::{AppState, TransferViewMode};
use crate::fs::remote::RemoteConn;
use crate::fs::transfer::engine::TransferEngine;
use crate::fs::transfer::job::{TransferJob, TransferOperation};
use crate::fs::transfer::options::TransferOptions;
use std::path::PathBuf;

/// Ensure the transfer UI + engine exist on `state`.
pub fn ensure_transfer_ui(state: &mut AppState) {
    if state.transfer.is_none() {
        let (engine, rx) = TransferEngine::new();
        state.transfer = Some(crate::app::state::transfer_state::TransferUIState::new(
            engine, rx,
        ));
    }
}

/// Submit a job (local or SSH) and show the minimized transfer bar.
pub fn submit_job(state: &mut AppState, job: TransferJob) {
    for src in &job.sources {
        crate::fs::transfer::history::add_source_path(src);
    }
    if !job.destination.as_os_str().is_empty() {
        crate::fs::transfer::history::add_dest_path(&job.destination);
    }

    ensure_transfer_ui(state);
    if let Some(ref mut ts) = state.transfer {
        ts.engine.submit_job(job);
        ts.view_mode = TransferViewMode::Minimized;
    }
    state.dialogs.clear();
}

/// Convenience: enqueue a job with optional SSH endpoints.
pub fn submit_simple(
    state: &mut AppState,
    operation: TransferOperation,
    sources: Vec<PathBuf>,
    destination: PathBuf,
    options: TransferOptions,
    src_ssh: Option<RemoteConn>,
    dst_ssh: Option<RemoteConn>,
) {
    let job =
        TransferJob::new(operation, sources, destination, options).with_remotes(src_ssh, dst_ssh);
    submit_job(state, job);
}

/// Enqueues packing `sources` into the new archive `destination`.
pub fn submit_compress(
    state: &mut AppState,
    sources: Vec<PathBuf>,
    destination: PathBuf,
    options: crate::fs::archive::create::CompressOptions,
) {
    let job = TransferJob::new(
        TransferOperation::Compress,
        sources,
        destination,
        TransferOptions::default(),
    )
    .with_compress(options);
    submit_job(state, job);
}

/// Enqueue ApplyCommand (`%f` = each source path) on the Transfer Engine UI.
///
/// Opens a Terminal screen so captured stdout/stderr (including SGR) is visible.
pub fn submit_apply_command(state: &mut AppState, template: String, targets: Vec<PathBuf>) {
    let job = TransferJob::new(
        TransferOperation::ApplyCommand,
        targets,
        PathBuf::new(),
        TransferOptions::default(),
    )
    .with_shell_template(template.clone());
    let limit = state.screens.terminal_lines;
    state.push_screen(Screen::Terminal(TerminalState::for_job(
        template, job.id, limit,
    )));
    submit_job(state, job);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::AppState;

    #[tokio::test]
    async fn submit_apply_command_opens_running_terminal_screen() {
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        submit_apply_command(&mut state, "echo %f".into(), vec![PathBuf::from("a.txt")]);
        match state.screens.last() {
            Some(Screen::Terminal(ts)) => {
                assert_eq!(ts.command, "echo %f");
                assert!(ts.is_running());
                assert!(ts.job_id.is_some());
                assert!(ts.output.is_empty());
            }
            other => panic!("expected Terminal screen, got {other:?}"),
        }
    }
}

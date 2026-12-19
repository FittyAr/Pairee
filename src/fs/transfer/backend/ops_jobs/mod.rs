//! Wipe / Compress / ApplyCommand / Restore backends for the
//! Transfer Engine.
//!
//! Pattern: **Strategy** (per-op runner); archive loops report and check
//! cancellation through [crate::fs::progress::ArchiveReport].

pub(super) mod archive;
mod cmd;
mod restore;
mod wipe;

use super::super::job::{TransferOperation, TransferResults};
use crate::fs::archive::create::CompressOptions;
use crate::fs::transfer::control::JobControl;
use anyhow::anyhow;
use std::path::PathBuf;

pub async fn run_ops_job(
    operation: TransferOperation,
    (sources, destination): (Vec<PathBuf>, PathBuf),
    (shell_template, compress): (Option<String>, CompressOptions),
    control: JobControl,
) -> Result<TransferResults, anyhow::Error> {
    match operation {
        TransferOperation::Wipe => blocking(move || wipe::run_wipe(sources, control)).await,
        TransferOperation::Compress => {
            archive::run_compress(sources, destination, compress, control).await
        }
        TransferOperation::ApplyCommand => {
            let template = shell_template
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| anyhow!("ApplyCommand requires a shell template"))?;
            blocking(move || cmd::run_apply_command(sources, template, control)).await
        }
        TransferOperation::Restore => {
            blocking(move || restore::run_restore(sources, control)).await
        }
        other => Err(anyhow!("ops backend does not handle {}", other.label())),
    }
}

/// Runs a blocking per-file job on Tokio's blocking pool.
async fn blocking(
    job: impl FnOnce() -> anyhow::Result<TransferResults> + Send + 'static,
) -> anyhow::Result<TransferResults> {
    tokio::task::spawn_blocking(job)
        .await
        .map_err(|e| anyhow!("ops task join error: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::cmd::{run_shell_command_blocking, split_command_output};

    #[test]
    fn split_command_output_strips_cr_and_keeps_sgr() {
        let lines = split_command_output("\x1b[31mred\x1b[0m\r\nnext\n");
        assert_eq!(
            lines,
            vec!["\x1b[31mred\x1b[0m".to_string(), "next".to_string()]
        );
    }

    #[test]
    fn split_command_output_empty_is_empty() {
        assert!(split_command_output("").is_empty());
        assert!(split_command_output("\n").is_empty());
    }

    #[test]
    fn test_run_shell_command_captures_echo() {
        let text =
            run_shell_command_blocking("echo hello", &|| false).expect("echo should succeed");
        assert!(
            text.to_lowercase().contains("hello"),
            "expected echo output, got {text:?}"
        );
    }

    #[test]
    fn a_cancelled_command_is_killed() {
        let script = if cfg!(windows) {
            "ping -n 60 127.0.0.1 >NUL"
        } else {
            "sleep 60"
        };
        let started = std::time::Instant::now();
        let cancelled = || started.elapsed() >= std::time::Duration::from_millis(300);
        assert!(run_shell_command_blocking(script, &cancelled).is_err());
        assert!(
            started.elapsed() < std::time::Duration::from_secs(20),
            "the command was not stopped"
        );
    }
}

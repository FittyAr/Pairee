use crate::app::context::AppContext;
use crate::app::state::{AppState, PopupType, Screen, TerminalState};
use crate::config::localization::t;
use crate::terminal::TerminalBackend;
use anyhow::Result;
use std::path::Path;

/// Hands the terminal to `run` (the interface is suspended: no raw mode,
/// main screen, no mouse capture), waits for Enter so its output can be
/// read, then takes the terminal back. The caller repaints the whole
/// screen afterwards.
fn on_suspended_terminal<T>(run: impl FnOnce() -> T) -> std::io::Result<T> {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let suspended = crate::terminal::suspend::suspend()?;
    let result = run();
    // Best effort: a terminal that went away must not panic here.
    let _ = writeln!(std::io::stdout(), "\n{}", t("shell_press_enter"));
    let _ = std::io::stdout().flush();
    let mut buffer = String::new();
    let _ = std::io::stdin().read_line(&mut buffer);
    suspended.resume()?;
    Ok(result)
}

/// [`on_suspended_terminal`], then clears the screen so the next frame
/// paints everything. Does NOT drop/recreate TerminalBackend to avoid
/// double-restore.
fn with_suspended_tui<T>(
    terminal_backend: &mut TerminalBackend,
    run: impl FnOnce() -> T,
) -> Result<T> {
    terminal_backend.terminal.flush()?;
    let result = on_suspended_terminal(run)?;
    terminal_backend.terminal.clear()?;
    Ok(result)
}

/// Runs the open command of a file association (`program` with `args`,
/// no shell). A `terminal` program gets the terminal, as a command line
/// does: the interface is suspended until it ends and Enter is pressed,
/// then repainted. Any other is started detached (no terminal, its own
/// session), so it can neither write over the interface nor read its
/// keys. A program that cannot be started is reported.
pub fn open_with_association(state: &mut AppState, program: &str, args: &[String], terminal: bool) {
    let mut command = std::process::Command::new(program);
    command.args(args);
    let started = if terminal {
        let ran = on_suspended_terminal(|| command.status());
        // Whatever happened on the terminal, the frame is painted anew.
        state.redraw.needs_clear = true;
        ran.and_then(|status| status.map(|_| ()))
    } else {
        crate::shell::spawn_detached(&mut command).map(|_| ())
    };
    if let Err(e) = started {
        state.dialogs.replace(PopupType::error(
            t("error_association_failed")
                .replacen("{}", program, 1)
                .replacen("{}", &e.to_string(), 1),
        ));
    }
}

/// Runs the user's command line `command_str` in the active panel's folder,
/// on a terminal screen inside Pairee's layout: on the local machine, or on
/// a terminal of the server of an SSH panel. Interactive programs work
/// there (an emulated terminal), the panels come back with the screens
/// keys while it runs, and Enter closes it once it ended. A panel that
/// cannot run commands (FTP, WebDAV, S3, inside an archive) gets an error
/// dialog instead of a local command run in a folder that does not exist.
pub fn run_in_active_panel(state: &mut AppState, command_str: &str, context: &AppContext) {
    let command = command_str.trim().to_string();
    if command.is_empty() {
        return;
    }
    let limit = state.screens.terminal_lines;
    let panel = state.get_active_panel();
    let (dir, source) = (panel.current_path.clone(), panel.source.clone());
    let caps = source.capabilities();
    let ts = if caps.local_tools {
        if context.config.settings.automatic_update_env_variables {
            crate::app::sys_helpers::refresh_env_vars();
        }
        TerminalState::spawn(command, &dir, limit)
    } else if let Some(conn) = source.remote().filter(|_| caps.run_commands) {
        TerminalState::spawn_remote(command, conn.clone(), dir, limit)
    } else {
        state
            .dialogs
            .replace(PopupType::error(t("shell_remote_unsupported")));
        return;
    };
    state.push_screen(Screen::Terminal(ts));
}

// Suspends TUI and launches an external program with a fully-resolved argv.
//
// This intentionally does NOT route through a shell, so a file path that
// contains shell metacharacters cannot trigger command injection. Use this
// for file-association handlers where the file path is derived from a
// (potentially attacker-controlled) filename.
pub fn execute_external_program(
    _target_path: &Path,
    program: &str,
    args: &[String],
    context: &AppContext,
    terminal_backend: &mut TerminalBackend,
) -> Result<()> {
    if context.config.settings.automatic_update_env_variables {
        crate::app::sys_helpers::refresh_env_vars();
    }

    if program.is_empty() {
        anyhow::bail!("Cannot execute empty program");
    }

    let status = with_suspended_tui(terminal_backend, || {
        std::process::Command::new(program)
            .args(args)
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
    })?;

    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => anyhow::bail!("Program exited with status {}", s),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn a_graphical_association_runs_without_the_terminal() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("fds");
        // Read the shell's streams before any redirection: a shell may apply
        // `> file` to itself while it runs the command (dash does), so the
        // links are taken in command substitutions, which leave its own
        // streams alone, and only then written out.
        let script = format!(
            "a=$(readlink /proc/$$/fd/0); b=$(readlink /proc/$$/fd/1); \
             c=$(readlink /proc/$$/fd/2); \
             printf '%s\\n' \"$a\" \"$b\" \"$c\" > '{}.tmp'; mv '{0}.tmp' '{0}'",
            out.display()
        );
        let mut state = AppState::new(".".into(), ".".into());
        open_with_association(&mut state, "sh", &["-c".into(), script], false);
        assert!(state.dialogs.top().is_none(), "no error");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !out.exists() {
            assert!(
                std::time::Instant::now() < deadline,
                "the program never ran"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // The shell's own streams: nothing reaches (or reads) Pairee's terminal.
        let fds = std::fs::read_to_string(&out).unwrap();
        assert_eq!(fds, "/dev/null\n/dev/null\n/dev/null\n");
    }

    #[test]
    fn a_program_that_cannot_start_is_reported() {
        let mut state = AppState::new(".".into(), ".".into());
        open_with_association(&mut state, "pairee-no-such-program", &[], false);
        assert!(matches!(state.dialogs.top(), Some(PopupType::Error(_))));
    }
}

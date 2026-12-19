//! Task list (Ctrl+W): running processes with a filter. Ending or
//! restarting one asks first, naming it, and only a row the filter shows
//! can be picked.

use crate::app::context::AppContext;
use crate::app::state::popup::{ConfirmEndProcess, TaskListDialog};
use crate::app::state::popup::{Dialog, KeyHandler, KeyOutcome};
use crate::app::state::{AppState, PopupType};
use crate::app::sys_helpers::{EndSignal, end_process, get_process_list, wait_for_exit};
use crate::config::localization::t;
use crate::keybindings::Action;
use crossterm::event::{KeyCode, KeyEvent};
use std::time::Duration;

/// How long ending a process waits for it to go before the list is read
/// again (a process that cleans up on `SIGTERM` usually needs far less).
const END_WAIT: Duration = Duration::from_secs(1);

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    _context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    let Some(dialog) = state.dialogs.top_mut_as::<TaskListDialog>() else {
        return Err(());
    };
    if dialog.is_filtering {
        match key.code {
            KeyCode::Esc => {
                dialog.filter_query.clear();
                dialog.is_filtering = false;
                dialog.cursor_idx = 0;
                dialog.arrange();
            }
            KeyCode::Enter => dialog.is_filtering = false,
            _ => {
                if dialog.filter_query.handle_edit_key(&key).consumed() {
                    dialog.arrange();
                }
            }
        }
        return Ok(None);
    }
    match key.code {
        KeyCode::Esc if !dialog.filter_query.is_empty() => {
            dialog.filter_query.clear();
            dialog.cursor_idx = 0;
            dialog.arrange();
        }
        KeyCode::Esc => state.dialogs.clear(),
        KeyCode::Char('/') => dialog.is_filtering = true,
        KeyCode::Up => dialog.cursor_idx = dialog.cursor_idx.saturating_sub(1),
        KeyCode::Down => {
            if dialog.cursor_idx + 1 < dialog.shown_count() {
                dialog.cursor_idx += 1;
            }
        }
        KeyCode::Char('s' | 'S') => {
            dialog.sort = dialog.sort.next();
            dialog.cursor_idx = 0;
            dialog.arrange();
        }
        KeyCode::Char('h' | 'H') => {
            dialog.show_kernel = !dialog.show_kernel;
            dialog.arrange();
        }
        KeyCode::Delete | KeyCode::Char('k' | 'K') => ask_to_end(state, false),
        KeyCode::Char('r' | 'R') => ask_to_end(state, true),
        _ => {}
    }
    Ok(None)
}

/// Asks before ending (or restarting) the selected process; nothing when
/// no row is selected (an empty list, or a filter matching nothing).
fn ask_to_end(state: &mut AppState, restart: bool) {
    let Some(task) = state
        .dialogs
        .top_as::<TaskListDialog>()
        .and_then(TaskListDialog::selected)
    else {
        return;
    };
    let question = ConfirmEndProcess {
        pid: task.pid,
        name: task.name.clone(),
        restart,
    };
    state.dialogs.push(question);
}

/// Keys of [`ConfirmEndProcess`]: Enter (or `y`) asks the process to end
/// (`SIGTERM`), `f` forces it (`SIGKILL`), Esc (or `n`) cancels. The task
/// list underneath is read again afterwards.
fn handle_confirm(state: &mut AppState, key: KeyEvent, _context: &mut AppContext) -> KeyOutcome {
    let signal = match key.code {
        KeyCode::Enter | KeyCode::Char('y' | 'Y') => Some(EndSignal::Terminate),
        KeyCode::Char('f' | 'F') => Some(EndSignal::Kill),
        KeyCode::Esc | KeyCode::Char('n' | 'N') => None,
        _ => return Err(()),
    };
    let Some(question) = state.dialogs.pop_as::<ConfirmEndProcess>() else {
        return Err(());
    };
    if let Some(signal) = signal {
        end_confirmed(state, &question, signal);
    }
    Ok(None)
}

/// Ends (or restarts) the confirmed process, reads the list again and says
/// what went wrong, if anything.
fn end_confirmed(state: &mut AppState, question: &ConfirmEndProcess, signal: EndSignal) {
    let outcome = if question.restart {
        crate::app::sys_helpers::restart_process(question.pid, signal)
            .map(|_| true)
            .map_err(|e| t("error_restart_process_failed").replace("{}", &e.to_string()))
    } else {
        end_process(question.pid, signal)
            .map(|()| wait_for_exit(question.pid, END_WAIT))
            .map_err(|e| t("error_kill_process_failed").replace("{}", &e.to_string()))
    };
    reload(state);
    let message = match outcome {
        Ok(true) => return,
        Ok(false) => PopupType::info(
            t("task_list_still_running")
                .replacen("{}", &question.name, 1)
                .replacen("{}", &question.pid.to_string(), 1),
        ),
        Err(message) => PopupType::error(message),
    };
    state.dialogs.push(message);
}

/// Reads the processes again, keeping the filter, the order and the
/// cursor, and measures each one's share of the processor since then.
pub(super) fn reload(state: &mut AppState) {
    if let Some(dialog) = state.dialogs.top_mut_as::<TaskListDialog>() {
        dialog.replace_tasks(
            get_process_list(),
            crate::app::sys_helpers::process::clock_ticks_per_second(),
        );
    }
}

impl Dialog for TaskListDialog {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn resizable(&self) -> bool {
        true
    }
}

impl Dialog for ConfirmEndProcess {
    fn key_handler(&self) -> KeyHandler {
        handle_confirm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::ProcessEntry;
    use crate::config::AppConfig;
    use crossterm::event::KeyModifiers;

    fn entry(pid: u32, name: &str) -> ProcessEntry {
        ProcessEntry {
            pid,
            name: name.to_string(),
            ..Default::default()
        }
    }

    /// A task list of `tasks` filtered by `filter`.
    fn task_list(tasks: Vec<ProcessEntry>, filter: &str) -> AppState {
        let mut state = AppState::new(".".into(), ".".into());
        let mut dialog = TaskListDialog::new(tasks);
        dialog.filter_query = filter.into();
        dialog.arrange();
        state.dialogs.replace(PopupType::TaskListDialog(dialog));
        state
    }

    /// Hands `code` to the dialog on top, as the input dispatcher does.
    fn press(state: &mut AppState, code: KeyCode) {
        let mut context = AppContext::new(AppConfig::default());
        let handler = state.dialogs.top().unwrap().dialog().key_handler();
        let _ = handler(state, KeyEvent::new(code, KeyModifiers::NONE), &mut context);
    }

    #[test]
    fn a_row_the_filter_hides_cannot_be_ended() {
        // PID 1 is listed (dimmed, after the matches) but not shown.
        let mut state = task_list(vec![entry(1, "systemd"), entry(4242, "qa_dummy")], "zzz");
        for code in [KeyCode::Char('k'), KeyCode::Delete, KeyCode::Char('r')] {
            press(&mut state, code);
            assert!(
                state.dialogs.top_as::<TaskListDialog>().is_some(),
                "{code:?} asked about a hidden row"
            );
        }
    }

    #[test]
    fn ending_and_restarting_ask_first_naming_the_process() {
        let mut state = task_list(vec![entry(1, "systemd"), entry(4242, "qa_dummy")], "qa");
        press(&mut state, KeyCode::Char('k'));
        let asked = state.dialogs.top_as::<ConfirmEndProcess>().unwrap();
        assert_eq!((asked.pid, asked.name.as_str()), (4242, "qa_dummy"));
        assert!(!asked.restart);
        // Esc only closes the question: the list stays, nothing is sent.
        press(&mut state, KeyCode::Esc);
        assert!(state.dialogs.top_as::<TaskListDialog>().is_some());

        press(&mut state, KeyCode::Char('r'));
        let asked = state.dialogs.top_as::<ConfirmEndProcess>().unwrap();
        assert_eq!(asked.pid, 4242);
        assert!(asked.restart);
        press(&mut state, KeyCode::Char('n'));
        assert!(state.dialogs.top_as::<TaskListDialog>().is_some());
    }

    #[test]
    fn s_changes_the_order_and_h_shows_kernel_threads() {
        let kernel = ProcessEntry {
            kernel_thread: true,
            ..entry(2, "kthreadd")
        };
        let big = ProcessEntry {
            memory_kb: 900,
            ..entry(30, "big")
        };
        let mut state = task_list(vec![entry(10, "small"), big, kernel], "");
        let pids = |state: &AppState| {
            let dialog = state.dialogs.top_as::<TaskListDialog>().unwrap();
            dialog.tasks[..dialog.shown_count()]
                .iter()
                .map(|t| t.pid)
                .collect::<Vec<_>>()
        };
        assert_eq!(pids(&state), [10, 30]);
        press(&mut state, KeyCode::Char('h'));
        assert_eq!(pids(&state), [2, 10, 30]);
        // PID → CPU → memory.
        press(&mut state, KeyCode::Char('s'));
        press(&mut state, KeyCode::Char('s'));
        assert_eq!(pids(&state)[0], 30);
    }

    #[cfg(unix)]
    #[test]
    fn confirming_ends_the_process_and_rereads_the_list() {
        let pid =
            crate::shell::spawn_detached(std::process::Command::new("sleep").arg("30")).unwrap();
        let mut state = task_list(vec![entry(pid, "sleep")], "");
        press(&mut state, KeyCode::Char('k'));
        press(&mut state, KeyCode::Enter);
        assert!(
            !crate::app::sys_helpers::process::process_exists(pid),
            "SIGTERM ended it"
        );
        let list = state
            .dialogs
            .top_as::<TaskListDialog>()
            .expect("list stays");
        assert!(list.tasks.iter().all(|t| t.pid != pid), "list read again");
    }

    #[test]
    fn the_filter_puts_the_matches_first() {
        let tasks = ["nginx", "systemd", "bash", "sh"]
            .iter()
            .enumerate()
            .map(|(i, name)| entry(i as u32 + 1, name))
            .collect();
        let state = task_list(tasks, "sh");
        let dialog = state.dialogs.top_as::<TaskListDialog>().unwrap();
        let names: Vec<&str> = dialog.tasks.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["bash", "sh", "nginx", "systemd"]);
        assert_eq!(dialog.shown_count(), 2);
    }
}

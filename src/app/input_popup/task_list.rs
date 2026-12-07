//! Task list (Ctrl+W): running processes with a filter. Ending or
//! restarting one asks first, naming it, and only a row the filter shows
//! can be picked.

use crate::app::context::AppContext;
use crate::app::state::popup::{ConfirmEndProcess, TaskListDialog};
use crate::app::state::popup::{Dialog, KeyHandler, KeyOutcome};
use crate::app::state::{AppState, PopupType, ProcessEntry};
use crate::app::sys_helpers::{EndSignal, end_process, get_process_list, wait_for_exit};
use crate::app::text_filter::TextFilter;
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
    let Some(TaskListDialog {
        tasks,
        cursor_idx,
        filter_query,
        is_filtering,
    }) = state.dialogs.top_mut_as::<TaskListDialog>()
    else {
        return Err(());
    };
    if *is_filtering {
        match key.code {
            KeyCode::Esc => {
                filter_query.clear();
                *is_filtering = false;
                *cursor_idx = 0;
                apply_filter(tasks, filter_query.text());
            }
            KeyCode::Enter => {
                *is_filtering = false;
                clamp_cursor(tasks, filter_query.text(), cursor_idx);
            }
            _ => {
                if filter_query.handle_edit_key(&key).consumed() {
                    apply_filter(tasks, filter_query.text());
                    clamp_cursor(tasks, filter_query.text(), cursor_idx);
                }
            }
        }
        return Ok(None);
    }
    match key.code {
        KeyCode::Esc if !filter_query.is_empty() => {
            filter_query.clear();
            *cursor_idx = 0;
            apply_filter(tasks, filter_query.text());
        }
        KeyCode::Esc => state.dialogs.clear(),
        KeyCode::Char('/') => *is_filtering = true,
        KeyCode::Up => *cursor_idx = cursor_idx.saturating_sub(1),
        KeyCode::Down => {
            if *cursor_idx + 1 < get_matching_count(tasks, filter_query.text()) {
                *cursor_idx += 1;
            }
        }
        KeyCode::Delete | KeyCode::Char('k' | 'K') => ask_to_end(state, false),
        KeyCode::Char('r' | 'R') => ask_to_end(state, true),
        _ => {}
    }
    Ok(None)
}

/// The process under the cursor, when the filter shows it.
fn selected_task(dialog: &TaskListDialog) -> Option<&ProcessEntry> {
    let shown = get_matching_count(&dialog.tasks, dialog.filter_query.text());
    (dialog.cursor_idx < shown)
        .then(|| dialog.tasks.get(dialog.cursor_idx))
        .flatten()
}

/// Asks before ending (or restarting) the selected process; nothing when
/// no row is selected (an empty list, or a filter matching nothing).
fn ask_to_end(state: &mut AppState, restart: bool) {
    let Some(task) = state
        .dialogs
        .top_as::<TaskListDialog>()
        .and_then(selected_task)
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

/// Reads the processes again, keeping the filter and the cursor.
pub(super) fn reload(state: &mut AppState) {
    if let Some(TaskListDialog {
        tasks,
        cursor_idx,
        filter_query,
        ..
    }) = state.dialogs.top_mut_as::<TaskListDialog>()
    {
        *tasks = get_process_list();
        apply_filter(tasks, filter_query.text());
        clamp_cursor(tasks, filter_query.text(), cursor_idx);
    }
}

/// Keeps the cursor on a row matching the filter.
fn clamp_cursor(tasks: &[ProcessEntry], query: &str, cursor: &mut usize) {
    *cursor = (*cursor).min(get_matching_count(tasks, query).saturating_sub(1));
}

fn apply_filter(tasks: &mut Vec<ProcessEntry>, query: &str) {
    tasks.sort_by_key(|p| p.pid);
    let filter = TextFilter::new(query);
    *tasks = filter.matching_first(std::mem::take(tasks), |t| &t.name);
}

fn get_matching_count(tasks: &[ProcessEntry], query: &str) -> usize {
    let filter = TextFilter::new(query);
    tasks.iter().filter(|t| filter.matches(&t.name)).count()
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
    use crate::config::AppConfig;
    use crossterm::event::KeyModifiers;

    fn entry(pid: u32, name: &str) -> ProcessEntry {
        ProcessEntry {
            pid,
            name: name.to_string(),
            memory_kb: 0,
        }
    }

    /// A task list of `tasks` filtered by `filter`.
    fn task_list(tasks: Vec<ProcessEntry>, filter: &str) -> AppState {
        let mut state = AppState::new(".".into(), ".".into());
        let mut dialog = TaskListDialog {
            tasks,
            cursor_idx: 0,
            filter_query: filter.into(),
            is_filtering: false,
        };
        apply_filter(&mut dialog.tasks, filter);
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
    fn test_apply_filter_empty() {
        let mut tasks = vec![
            ProcessEntry {
                pid: 10,
                name: "foo".to_string(),
                memory_kb: 100,
            },
            ProcessEntry {
                pid: 5,
                name: "bar".to_string(),
                memory_kb: 200,
            },
        ];
        apply_filter(&mut tasks, "");
        assert_eq!(tasks[0].pid, 5);
        assert_eq!(tasks[1].pid, 10);
    }

    #[test]
    fn test_apply_filter_matching() {
        let mut tasks = vec![
            ProcessEntry {
                pid: 1,
                name: "nginx".to_string(),
                memory_kb: 100,
            },
            ProcessEntry {
                pid: 2,
                name: "systemd".to_string(),
                memory_kb: 200,
            },
            ProcessEntry {
                pid: 3,
                name: "bash".to_string(),
                memory_kb: 300,
            },
            ProcessEntry {
                pid: 4,
                name: "sh".to_string(),
                memory_kb: 400,
            },
        ];
        apply_filter(&mut tasks, "sh");
        // Matches "bash" and "sh"
        // Since we stable partition, matching should be first: "bash" (pid 3) and "sh" (pid 4)
        // Non-matching next: "nginx" (pid 1) and "systemd" (pid 2)
        assert_eq!(tasks[0].name, "bash");
        assert_eq!(tasks[1].name, "sh");
        assert_eq!(tasks[2].name, "nginx");
        assert_eq!(tasks[3].name, "systemd");

        let count = get_matching_count(&tasks, "sh");
        assert_eq!(count, 2);
    }
}

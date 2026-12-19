//! The task list (Ctrl+W): running processes, sorted by a column, with a
//! filter, and the kernel's own threads hidden unless asked for.

use crate::app::state::types::ProcessEntry;
use crate::app::text_filter::TextFilter;
use crate::app::text_input::TextField;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::time::Instant;

/// The column the processes are sorted by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TaskSort {
    #[default]
    Pid,
    /// Busiest first.
    Cpu,
    /// Largest first.
    Memory,
    Name,
}

impl TaskSort {
    /// The next column (`s`).
    pub fn next(self) -> Self {
        match self {
            Self::Pid => Self::Cpu,
            Self::Cpu => Self::Memory,
            Self::Memory => Self::Name,
            Self::Name => Self::Pid,
        }
    }
}

/// Running processes, with a filter.
#[derive(Debug, Clone)]
pub struct TaskListDialog {
    /// The shown processes first (filter and kernel threads), in `sort`
    /// order, then the hidden ones.
    pub tasks: Vec<ProcessEntry>,
    pub cursor_idx: usize,
    pub filter_query: TextField,
    pub is_filtering: bool,
    pub sort: TaskSort,
    /// Kernel threads are listed too (`h`).
    pub show_kernel: bool,
    /// When `tasks` was read: the processor share is measured from there.
    pub read_at: Instant,
}

impl TaskListDialog {
    pub fn new(tasks: Vec<ProcessEntry>) -> Self {
        let mut dialog = Self {
            tasks,
            cursor_idx: 0,
            filter_query: TextField::default(),
            is_filtering: false,
            sort: TaskSort::default(),
            show_kernel: false,
            read_at: Instant::now(),
        };
        dialog.arrange();
        dialog
    }

    /// Whether `task` is shown: it matches the filter and is not a kernel
    /// thread (unless those are shown).
    pub fn shows(&self, task: &ProcessEntry) -> bool {
        (self.show_kernel || !task.kernel_thread)
            && TextFilter::new(self.filter_query.text()).matches(&task.name)
    }

    /// How many processes are shown (they come first in `tasks`).
    pub fn shown_count(&self) -> usize {
        self.tasks.iter().take_while(|t| self.shows(t)).count()
    }

    /// The process under the cursor, when it is shown.
    pub fn selected(&self) -> Option<&ProcessEntry> {
        (self.cursor_idx < self.shown_count())
            .then(|| self.tasks.get(self.cursor_idx))
            .flatten()
    }

    /// Sorts the processes and puts the shown ones first, keeping the
    /// cursor on a shown row.
    pub fn arrange(&mut self) {
        let mut tasks = std::mem::take(&mut self.tasks);
        match self.sort {
            TaskSort::Pid => tasks.sort_by_key(|t| t.pid),
            TaskSort::Name => tasks.sort_by_cached_key(|t| (t.name.to_lowercase(), t.pid)),
            TaskSort::Memory => tasks.sort_by_key(|t| (Reverse(t.memory_kb), t.pid)),
            TaskSort::Cpu => tasks.sort_by(|a, b| {
                let busy = |t: &ProcessEntry| t.cpu_percent.unwrap_or(-1.0);
                busy(b).total_cmp(&busy(a)).then(a.pid.cmp(&b.pid))
            }),
        }
        let (shown, hidden): (Vec<_>, Vec<_>) = tasks.into_iter().partition(|t| self.shows(t));
        self.tasks = shown;
        self.tasks.extend(hidden);
        self.cursor_idx = self.cursor_idx.min(self.shown_count().saturating_sub(1));
    }

    /// Takes a fresh reading of the processes, measuring each one's share
    /// of the processor since the last reading.
    pub fn replace_tasks(&mut self, mut fresh: Vec<ProcessEntry>, ticks_per_second: f32) {
        let now = Instant::now();
        let seconds = now.duration_since(self.read_at).as_secs_f32();
        let before: HashMap<u32, u64> = self
            .tasks
            .iter()
            .filter_map(|t| Some((t.pid, t.cpu_ticks?)))
            .collect();
        for task in &mut fresh {
            task.cpu_percent = match (task.cpu_ticks, before.get(&task.pid)) {
                (Some(ticks), Some(&was)) if seconds > 0.0 => {
                    Some(ticks.saturating_sub(was) as f32 / ticks_per_second / seconds * 100.0)
                }
                _ => None,
            };
        }
        self.tasks = fresh;
        self.read_at = now;
        self.arrange();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn task(pid: u32, name: &str, memory_kb: u64, kernel_thread: bool) -> ProcessEntry {
        ProcessEntry {
            pid,
            name: name.into(),
            memory_kb,
            kernel_thread,
            ..Default::default()
        }
    }

    fn pids(dialog: &TaskListDialog) -> Vec<u32> {
        dialog.tasks.iter().map(|t| t.pid).collect()
    }

    #[test]
    fn kernel_threads_are_hidden_until_asked_for() {
        let mut dialog = TaskListDialog::new(vec![
            task(9, "kworker", 0, true),
            task(3, "bash", 10, false),
        ]);
        assert_eq!(dialog.shown_count(), 1);
        assert_eq!(dialog.selected().unwrap().name, "bash");
        dialog.show_kernel = true;
        dialog.arrange();
        assert_eq!(pids(&dialog), [3, 9]);
        assert_eq!(dialog.shown_count(), 2);
    }

    #[test]
    fn the_list_sorts_by_each_column() {
        let mut dialog = TaskListDialog::new(vec![
            task(1, "zsh", 50, false),
            task(2, "Alpha", 900, false),
            task(3, "make", 300, false),
        ]);
        assert_eq!(pids(&dialog), [1, 2, 3]);
        dialog.sort = TaskSort::Memory;
        dialog.arrange();
        assert_eq!(pids(&dialog), [2, 3, 1]);
        dialog.sort = TaskSort::Name;
        dialog.arrange();
        assert_eq!(pids(&dialog), [2, 3, 1]);
        assert_eq!(TaskSort::Name.next(), TaskSort::Pid);
    }

    #[test]
    fn the_processor_share_is_measured_between_readings() {
        let reading = |ticks: [u64; 2]| {
            vec![
                ProcessEntry {
                    pid: 1,
                    cpu_ticks: Some(ticks[0]),
                    ..task(1, "idle", 0, false)
                },
                ProcessEntry {
                    pid: 2,
                    cpu_ticks: Some(ticks[1]),
                    ..task(2, "busy", 0, false)
                },
            ]
        };
        let mut dialog = TaskListDialog::new(reading([10, 10]));
        assert!(dialog.tasks.iter().all(|t| t.cpu_percent.is_none()));
        dialog.read_at -= Duration::from_secs(2);
        // 100 ticks a second: 100 ticks in 2 seconds is half a processor.
        dialog.sort = TaskSort::Cpu;
        dialog.replace_tasks(reading([10, 110]), 100.0);
        assert_eq!(pids(&dialog), [2, 1]);
        let busy = dialog.tasks[0].cpu_percent.unwrap();
        assert!((busy - 50.0).abs() < 1.0, "{busy}");
        assert_eq!(dialog.tasks[1].cpu_percent, Some(0.0));
    }
}

use crate::app::state::popup::{ConfirmEndProcess, TaskListDialog, TaskSort};
use crate::config::localization::t;
use crate::ui::popup::centered_rect_in;
use crate::ui::popup::kit::{self, ListPopup, Scroll};
use crate::ui::popup::view::{DialogView, ViewCtx};
use crate::ui::text_width::pad_to_width;
use ratatui::{
    Frame,
    style::{Modifier, Style},
    text::{Line, Span},
};

/// Widths of the PID, name, processor and memory columns.
const WIDTHS: [usize; 4] = [8, 32, 7, 12];

impl DialogView for TaskListDialog {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size) = (cx.theme, cx.area);
        let (filter_query, is_filtering) = (&self.filter_query, self.is_filtering);
        // The column the list is sorted by is marked: ▲ smallest first,
        // ▼ largest first.
        let columns = [
            (TaskSort::Pid, "col_pid", "▲"),
            (TaskSort::Name, "col_process_name", "▲"),
            (TaskSort::Cpu, "col_cpu", "▼"),
            (TaskSort::Memory, "col_memory", "▼"),
        ];
        let titles: Vec<String> = columns
            .iter()
            .zip(WIDTHS)
            .map(|((sort, key, mark), width)| {
                let title = if self.sort == *sort {
                    format!("{} {mark}", t(key))
                } else {
                    t(key)
                };
                pad_to_width(&title, width)
            })
            .collect();
        let mut header = vec![Line::from(Span::styled(
            format!(" {} ", titles.join(" | ")),
            Style::default().add_modifier(Modifier::UNDERLINED),
        ))];
        if is_filtering || !filter_query.is_empty() {
            let typing = if is_filtering { "_" } else { "" };
            header.push(Line::from(Span::styled(
                format!(" {}: {}{}", t("task_list_filter"), filter_query, typing),
                Style::default().fg(theme.ui.warning),
            )));
            header.push(Line::from(""));
        }
        // Only the shown processes (they come first) can be picked.
        let rows: Vec<(String, Style)> = self.tasks[..self.shown_count()]
            .iter()
            .map(|task| {
                let cpu = task
                    .cpu_percent
                    .map_or_else(|| "-".to_string(), |share| format!("{share:.1}"));
                let style = if task.kernel_thread {
                    Style::default().fg(theme.ui.muted)
                } else {
                    theme.popup_fg()
                };
                (
                    format!(
                        " {:<w0$} | {} | {:>w2$} | {:>w3$.1} ",
                        task.pid,
                        pad_to_width(&task.name, WIDTHS[1]),
                        cpu,
                        task.memory_kb as f64 / 1024.0,
                        w0 = WIDTHS[0],
                        w2 = WIDTHS[2],
                        w3 = WIDTHS[3],
                    ),
                    style,
                )
            })
            .collect();
        let filtered = !filter_query.is_empty();
        if filtered && rows.is_empty() {
            header.push(Line::from(Span::styled(
                format!(" {}", t("task_list_no_match")),
                Style::default().fg(theme.ui.muted),
            )));
        }
        let hint_key = if is_filtering {
            "task_list_hint_filtering"
        } else if !filter_query.is_empty() {
            "task_list_hint_filtered"
        } else {
            "task_list_hint_normal"
        };
        let kernel_key = if self.show_kernel {
            "task_list_kernel_hide"
        } else {
            "task_list_kernel_show"
        };
        ListPopup {
            area: centered_rect_in(75, 60, size),
            title: t("task_list_title"),
            border: theme.ui.accent,
            // With a filter the header says that nothing matches.
            empty: (!filtered).then(|| t("task_list_empty")),
            header,
            rows,
            cursor: self.cursor_idx,
            scroll: Scroll::HalfPage,
            hint: Some(t(hint_key).replacen("{}", &t(kernel_key), 1)),
            scrollbar: None,
        }
        .render(f, theme);
    }
}

/// "End «name» (PID n)?" with what Enter and F do.
impl DialogView for ConfirmEndProcess {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (title, question) = if self.restart {
            ("task_restart_title", "task_restart_text")
        } else {
            ("task_end_title", "task_end_text")
        };
        let body = format!(
            "{}\n\n{}\n\n{}",
            t(question)
                .replacen("{}", &self.name, 1)
                .replacen("{}", &self.pid.to_string(), 1),
            t("task_end_explain"),
            t("task_end_hint"),
        );
        kit::TextBox {
            size: (64, 14),
            title: t(title),
            border: kit::fg(cx.theme.ui.danger),
            body: body.into(),
            body_style: cx.theme.popup_fg(),
        }
        .render_wrapped(f, cx.area, cx.theme);
    }
}

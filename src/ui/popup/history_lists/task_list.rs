use crate::app::state::popup::{ConfirmEndProcess, TaskListDialog};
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

impl DialogView for TaskListDialog {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size) = (cx.theme, cx.area);
        let TaskListDialog {
            tasks,
            cursor_idx,
            filter_query,
            is_filtering,
        } = self;
        let mut header = vec![Line::from(Span::styled(
            format!(
                " {} | {} | {} ",
                pad_to_width(&t("col_pid"), 8),
                pad_to_width(&t("col_process_name"), 35),
                pad_to_width(&t("col_memory"), 12)
            ),
            Style::default().add_modifier(Modifier::UNDERLINED),
        ))];
        if *is_filtering || !filter_query.is_empty() {
            let typing = if *is_filtering { "_" } else { "" };
            header.push(Line::from(Span::styled(
                format!(" {}: {}{}", t("task_list_filter"), filter_query, typing),
                Style::default().fg(theme.ui.warning),
            )));
            header.push(Line::from(""));
        }
        // A filter hides the processes it does not match (they are listed
        // after the matching ones): only a shown row can be picked.
        let filter = crate::app::text_filter::TextFilter::new(filter_query.text());
        let rows: Vec<(String, Style)> = tasks
            .iter()
            .take_while(|task| filter.matches(&task.name))
            .map(|task| {
                let mem_mb = (task.memory_kb as f64) / 1024.0;
                (
                    format!(
                        " {:<8} | {} | {:<12.1} ",
                        task.pid,
                        pad_to_width(&task.name, 35),
                        mem_mb
                    ),
                    theme.popup_fg(),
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
        let hint_key = if *is_filtering {
            "task_list_hint_filtering"
        } else if !filter_query.is_empty() {
            "task_list_hint_filtered"
        } else {
            "task_list_hint_normal"
        };
        ListPopup {
            area: centered_rect_in(70, 60, size),
            title: t("task_list_title"),
            border: theme.ui.accent,
            // With a filter the header says that nothing matches.
            empty: (!filtered).then(|| t("task_list_empty")),
            header,
            rows,
            cursor: *cursor_idx,
            scroll: Scroll::HalfPage,
            hint: Some(t(hint_key)),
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

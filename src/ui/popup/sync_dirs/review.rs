//! Review list: one row per difference with its action, a summary line,
//! and the delete confirmation on top.

use super::bytes;
use crate::app::state::popup::{SyncDialog, SyncReview};
use crate::config::localization::t;
use crate::fs::sync::{SyncAction, SyncItem, SyncSummary};
use crate::ui::popup::centered_rect_in;
use crate::ui::popup::kit::{ListPopup, Scroll, TextBox};
use crate::ui::resolved_theme::ResolvedTheme;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Text},
};

/// Width of the action and kind columns.
const ACTION_WIDTH: usize = 10;
const KIND_WIDTH: usize = 14;
const SIZE_WIDTH: usize = 10;

pub(super) fn render(
    f: &mut Frame,
    dialog: &SyncDialog,
    review: &SyncReview,
    theme: &ResolvedTheme,
    size: Rect,
) {
    let summary = review.summary();
    let area = centered_rect_in(90, 80, size);
    // What the borders and the other columns leave to the path.
    let path_width = usize::from(area.width.saturating_sub(2))
        .saturating_sub(ACTION_WIDTH + KIND_WIDTH + SIZE_WIDTH + 5);
    let rows = review
        .visible()
        .into_iter()
        .map(|idx| row(&review.items[idx], path_width, theme))
        .collect();
    let header = vec![
        Line::from(summary_text(&summary)),
        Line::from(format!(
            " {:<ACTION_WIDTH$} {:<KIND_WIDTH$} {:>SIZE_WIDTH$}  {}",
            t("sync_col_action"),
            t("sync_col_status"),
            t("sync_col_size"),
            t("sync_col_path"),
        ))
        .style(Style::default().add_modifier(Modifier::BOLD)),
    ];
    ListPopup {
        area,
        title: super::title(dialog.options.direction),
        border: theme.ui.warning,
        empty: Some(t("sync_no_differences")),
        header,
        rows,
        cursor: review.cursor,
        scroll: Scroll::HalfPage,
        hint: Some(t("sync_review_hint")),
        scrollbar: None,
    }
    .render(f, theme);
    if review.confirming {
        render_confirm(f, &summary, theme, size);
    }
}

/// A review row; a path longer than `path_width` is cut from the left with
/// `…`, so its file name stays visible.
fn row(item: &SyncItem, path_width: usize, theme: &ResolvedTheme) -> (String, Style) {
    let color = match item.action {
        SyncAction::CopyToRight => theme.ui.success_alt,
        SyncAction::CopyToLeft => theme.ui.accent_alt,
        SyncAction::DeleteLeft | SyncAction::DeleteRight => theme.ui.error,
        SyncAction::Skip => theme.ui.muted,
    };
    let size = item.left_bytes.max(item.right_bytes);
    let mut path = item.rel_path.display().to_string();
    if item.is_dir() {
        path.push(std::path::MAIN_SEPARATOR);
    }
    let text = format!(
        " {:<ACTION_WIDTH$} {:<KIND_WIDTH$} {:>SIZE_WIDTH$}  {}",
        t(item.action.label_key()),
        t(item.kind.label_key()),
        bytes(size),
        crate::text_width::shorten_left(&path, path_width),
    );
    (text, Style::default().fg(color))
}

fn summary_text(s: &SyncSummary) -> String {
    t("sync_summary")
        .replacen("{}", &s.copy_right.to_string(), 1)
        .replacen("{}", &bytes(s.copy_right_bytes), 1)
        .replacen("{}", &s.copy_left.to_string(), 1)
        .replacen("{}", &bytes(s.copy_left_bytes), 1)
        .replacen("{}", &s.delete.to_string(), 1)
        .replacen("{}", &bytes(s.delete_bytes), 1)
        .replacen("{}", &s.skipped.to_string(), 1)
        .replacen("{}", &s.equal.to_string(), 1)
}

fn render_confirm(f: &mut Frame, s: &SyncSummary, theme: &ResolvedTheme, size: Rect) {
    let question = t("sync_confirm_delete")
        .replacen("{}", &s.delete.to_string(), 1)
        .replacen("{}", &bytes(s.delete_bytes), 1)
        .replacen("{}", &(s.copy_right + s.copy_left).to_string(), 1);
    TextBox {
        size: (60, 7),
        title: t("sync_confirm_title"),
        border: Style::default().fg(theme.ui.error),
        body: Text::from(vec![
            Line::from(""),
            Line::from(question),
            Line::from(""),
            Line::from(t("sync_confirm_hint")),
        ]),
        body_style: theme.popup_fg(),
    }
    .render_wrapped(f, size, theme);
}

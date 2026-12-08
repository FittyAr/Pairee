use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

use crate::app::state::TransferUIState;
use crate::config::localization::t;
use crate::ui::panel::helpers::format_date;
use crate::ui::wrap::wrap_text;

/// Width of the conflict dialog, borders included.
const DIALOG_WIDTH: u16 = 60;

pub fn render_conflict_dialog(
    f: &mut Frame,
    area: Rect,
    ts: &TransferUIState,
    theme: &crate::ui::resolved_theme::ResolvedTheme,
) {
    let (_, file_path, conflict) = match &ts.active_conflict_info {
        Some(c) => c,
        None => return,
    };

    // The texts, each wrapped at the dialog's inner width so the dialog
    // grows to show every line: long paths take several lines, and both
    // the source and the destination are shown whole.
    let width = DIALOG_WIDTH.min(area.width);
    let inner_width = usize::from(width.saturating_sub(2));

    let title_text = t("transfer_conflict_exists").replace(
        "{}",
        &file_path.file_name().unwrap_or_default().to_string_lossy(),
    );
    let src_size_str = bytesize::ByteSize(conflict.src_size).to_string();
    let dst_size_str = bytesize::ByteSize(conflict.dst_size).to_string();
    let time = |time: Option<std::time::SystemTime>| match time {
        Some(_) => format_date(time),
        None => t("transfer_unknown"),
    };
    let comparison_text = t("transfer_conflict_compare")
        .replace("{src}", &crate::fs::display_path(&conflict.src_path))
        .replace("{src_size}", &src_size_str)
        .replace("{src_time}", &time(conflict.src_modified))
        .replace("{dst}", &crate::fs::display_path(&conflict.dst_path))
        .replace("{dst_size}", &dst_size_str)
        .replace("{dst_time}", &time(conflict.dst_modified));
    let options_text = t("transfer_conflict_keys");

    let sections = [
        (title_text, theme.ui.strong, Modifier::BOLD),
        (comparison_text, theme.ui.secondary, Modifier::empty()),
        (options_text, theme.ui.warning, Modifier::BOLD),
    ]
    .map(|(text, color, modifier)| {
        let lines: Vec<Line<'static>> = wrap_text(&text, inner_width)
            .into_iter()
            .map(Line::raw)
            .collect();
        let style = Style::default().fg(color).add_modifier(modifier);
        (lines, style)
    });
    let content_height: usize = sections.iter().map(|(lines, _)| lines.len()).sum();
    let height = u16::try_from(content_height + 2).unwrap_or(u16::MAX);

    // Centered over the transfer panel; a click on it stays in it (the
    // panel's placement is the one the mouse moves, so only the body).
    let dialog_area = crate::ui::popup::centered_area(width, height, area);
    crate::ui::hit::register(dialog_area, crate::ui::hit::HitTarget::PopupBody);

    f.render_widget(Clear, dialog_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(t("transfer_conflict_title"))
        .border_style(Style::default().fg(theme.ui.error))
        .style(Style::default().bg(theme.ui.alert_bg));

    let inner_area = block.inner(dialog_area);
    f.render_widget(block, dialog_area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            sections
                .iter()
                .map(|(lines, _)| Constraint::Length(u16::try_from(lines.len()).unwrap_or(0))),
        )
        .split(inner_area);

    for ((lines, style), chunk) in sections.into_iter().zip(chunks.iter()) {
        f.render_widget(Paragraph::new(lines).style(style), *chunk);
    }
}

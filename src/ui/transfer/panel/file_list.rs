use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Row, Table};

use crate::app::state::TransferUIState;
use crate::config::localization::t;
use crate::fs::transfer::job::{TransferJob, TransferResults};
use crate::ui::scrollbar::{self, ScrollTargetId, ScrollbarSurface};
use crate::ui::scrollbar::{ScrollTarget, ScrollView};

pub(crate) fn render_file_list_tab(
    f: &mut Frame,
    area: Rect,
    ts: &TransferUIState,
    job: &TransferJob,
    theme: &crate::ui::resolved_theme::ResolvedTheme,
    scrollbar: Option<&crate::ui::scrollbar::ScrollbarUiState>,
) {
    let res = &job.results;
    let total_files = res.failed_files.len() + res.skipped_files.len() + res.completed_files.len();

    if total_files == 0 {
        let empty_p = Paragraph::new(t("transfer_no_files")).style(
            Style::default()
                .fg(theme.ui.secondary)
                .add_modifier(Modifier::ITALIC),
        );
        f.render_widget(empty_p, area);
        return;
    }

    let height = area.height.saturating_sub(3) as usize;
    let cursor = ts.file_list_cursor;

    let start = scrollbar::centered_scroll(cursor, total_files, height);
    let end = start + height.min(total_files.saturating_sub(start));

    let widths = [STATUS_WIDTH, 0, SIZE_WIDTH, HASH_WIDTH];
    // The path column takes what the others and the borders leave.
    let fixed: u16 = widths.iter().sum::<u16>() + COLUMN_GAPS + 2;
    let path_cells = PathCells {
        base: job.sources.first().and_then(|p| p.parent()),
        width: usize::from(area.width.saturating_sub(fixed)),
    };
    let rows: Vec<Row> = (start..end)
        .map(|i| file_row(res, i, i == cursor, &path_cells, theme))
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(STATUS_WIDTH),
            Constraint::Min(PATH_MIN_WIDTH),
            Constraint::Length(SIZE_WIDTH),
            Constraint::Length(HASH_WIDTH),
        ],
    )
    .header(
        Row::new(
            [
                "transfer_col_status",
                "transfer_col_path",
                "transfer_col_size",
                "transfer_col_hashes",
            ]
            .map(t),
        )
        .style(
            Style::default()
                .fg(theme.ui.accent)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    )
    .row_highlight_style(Style::default());

    let mut table_state = ratatui::widgets::TableState::default();
    table_state.select(Some(cursor.saturating_sub(start)));

    f.render_stateful_widget(table, area, &mut table_state);

    scrollbar::render_vertical_inside_block(
        f,
        area,
        ScrollView {
            content_len: total_files,
            viewport_len: height.max(1),
            offset: start,
        },
        theme,
        ScrollTarget {
            surface: ScrollbarSurface::Popup,
            hits: scrollbar,
            id: ScrollTargetId::TransferFiles,
        },
    );
}

const STATUS_WIDTH: u16 = 10;
const PATH_MIN_WIDTH: u16 = 30;
const SIZE_WIDTH: u16 = 12;
const HASH_WIDTH: u16 = 15;
/// Spaces between the four columns.
const COLUMN_GAPS: u16 = 3;

/// How a file's path is shown: relative to the folder the job's items were
/// in, cut from the left (with `…`) so the file name stays visible.
struct PathCells<'a> {
    base: Option<&'a std::path::Path>,
    width: usize,
}

impl PathCells<'_> {
    fn text(&self, path: &std::path::Path) -> String {
        let shown = self
            .base
            .and_then(|base| path.strip_prefix(base).ok())
            .filter(|rel| !rel.as_os_str().is_empty())
            .unwrap_or(path);
        crate::text_width::shorten_left(&shown.to_string_lossy(), self.width)
    }
}

/// Row `i` of the list: failed files first, then skipped, then completed,
/// colored red/yellow/green (inverted when selected).
fn file_row(
    res: &TransferResults,
    i: usize,
    selected: bool,
    paths: &PathCells<'_>,
    theme: &crate::ui::resolved_theme::ResolvedTheme,
) -> Row<'static> {
    let f_len = res.failed_files.len();
    let s_len = res.skipped_files.len();
    let (cells, color, selected_fg) = if i < f_len {
        let f = &res.failed_files[i];
        let cells = [
            t("transfer_row_fail"),
            paths.text(f.refused_path()),
            "-".to_string(),
            f.error.clone(),
        ];
        (cells, theme.ui.danger, theme.ui.strong)
    } else if i < f_len + s_len {
        let f = &res.skipped_files[i - f_len];
        let cells = [
            t("transfer_row_skip"),
            paths.text(&f.src),
            "-".to_string(),
            f.reason.clone(),
        ];
        (cells, theme.ui.warning, theme.ui.badge_fg)
    } else {
        let f = &res.completed_files[i - f_len - s_len];
        let src_hash = f.src_hash.as_deref().unwrap_or("-");
        let dst_hash = f.dst_hash.as_deref().unwrap_or("-");
        let hash_text = format!(
            "{} : {}",
            &src_hash[..src_hash.len().min(4)],
            &dst_hash[..dst_hash.len().min(4)]
        );
        let cells = [
            t("transfer_row_ok"),
            paths.text(&f.src),
            bytesize::ByteSize(f.size).to_string(),
            hash_text,
        ];
        (cells, theme.ui.success, theme.ui.badge_fg)
    };
    let style = if selected {
        Style::default()
            .fg(selected_fg)
            .bg(color)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(color)
    };
    Row::new(cells).style(style)
}

mod brief;
pub(crate) mod helpers;
mod list_ctx;
mod table_view;

use crate::app::context::AppContext;
use crate::app::state::{ActivePanel, PanelState};
use crate::config::localization::t;
use crate::ui::hit::{self, HitTarget};
use crate::ui::scrollbar::{self, ScrollTargetId, ScrollbarSurface, ScrollbarUiState};
use crate::ui::scrollbar::{ScrollTarget, ScrollView};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use brief::render_brief;
use helpers::{entry_size_text, fit_panel_title, format_file_size, free_space_text};
use list_ctx::ListCtx;
use table_view::render_table;

/// Entry point: dispatches to the correct view mode renderer.
/// Also renders optional footer lines (status, total info, free space) and scrollbar.
pub fn render_panel(
    f: &mut Frame,
    area: Rect,
    panel: &PanelState,
    (side, peek): (ActivePanel, Option<usize>),
    is_active: bool,
    context: &AppContext,
    scrollbar: Option<&ScrollbarUiState>,
) {
    let scroll_id = match side {
        ActivePanel::Left => ScrollTargetId::PanelLeft,
        ActivePanel::Right => ScrollTargetId::PanelRight,
    };
    hit::register(area, HitTarget::PanelBody(side));
    hit::register(
        Rect {
            x: area.x + 1,
            height: 1,
            width: area.width.saturating_sub(2),
            ..area
        },
        HitTarget::PanelTitle(side),
    );
    let theme = &context.theme();
    let settings = &context.config.settings;

    let border_color = if is_active {
        theme.panel_border
    } else {
        theme.ui.muted
    };

    // Inside the corners of the top border, left of the clock when it sits
    // over this panel's top-right corner.
    let screen = f.area();
    let clock = if crate::ui::clock::in_corner(settings)
        && area.y == screen.y
        && area.right() == screen.right()
    {
        crate::ui::clock::WIDTH
    } else {
        0
    };
    let title = fit_panel_title(
        panel,
        settings,
        usize::from(area.width.saturating_sub(2 + clock)),
    );

    // ── Count optional footer rows ────────────────────────────────────────────
    let show_status = settings.show_status_line;
    let show_total = settings.show_files_total_information;
    let show_free = settings.show_free_size;
    let show_scrollbar = settings.show_scrollbar;

    let footer_height = u16::from(show_status) + u16::from(show_total) + u16::from(show_free);

    // ── Split area: [block_with_list] + [footer lines] ────────────────────────
    let constraints: Vec<Constraint> = if footer_height > 0 {
        vec![Constraint::Min(3), Constraint::Length(footer_height)]
    } else {
        vec![Constraint::Percentage(100)]
    };

    let v_split = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    let list_area = v_split[0];
    let footer_area = if footer_height > 0 {
        Some(v_split[1])
    } else {
        None
    };

    // ── Build the panel block ─────────────────────────────────────────────────
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title(title)
        .style(Style::default().bg(theme.panel_bg));

    // ── Dispatch to view-specific renderer (list area only) ───────────────────
    let ctx = ListCtx {
        panel,
        side,
        peek,
        is_active,
        context,
        theme: context.theme(),
        highlighter: settings.highlight_files.then(|| context.highlighter()),
        quick_filter: panel
            .quick_filter_mask
            .as_deref()
            .map(crate::app::text_filter::TextFilter::new),
    };
    let shown = match table_view::for_mode(panel.view_mode) {
        Some(view) => render_table(f, list_area, block, &ctx, view),
        None => render_brief(f, list_area, block, &ctx),
    };

    // ── Optional scrollbar (fractional thumb via tui-scrollbar) ───────────────
    if show_scrollbar && !panel.entries.is_empty() {
        render_scrollbar(f, list_area, shown, theme, (scrollbar, scroll_id));
    }

    // ── Optional footer lines ─────────────────────────────────────────────────
    if let Some(footer_area) = footer_area {
        let footer_lines = footer_lines(panel, context);
        if !footer_lines.is_empty() {
            // The whole rows take the panel colors, not just their text.
            let fill = Style::default().fg(theme.panel_fg).bg(theme.panel_bg);
            f.render_widget(Paragraph::new(footer_lines).style(fill), footer_area);
        }
    }
}

/// Scrollbar of the entry list, inside the panel frame, for the window
/// the view drew (`shown`).
fn render_scrollbar(
    f: &mut Frame,
    list_area: Rect,
    shown: ScrollView,
    theme: &crate::ui::resolved_theme::ResolvedTheme,
    (hits, id): (Option<&ScrollbarUiState>, ScrollTargetId),
) {
    scrollbar::render_vertical_inside_block(
        f,
        list_area,
        shown,
        theme,
        ScrollTarget {
            surface: ScrollbarSurface::Panel,
            hits,
            id,
        },
    );
}

/// Status line, totals and free space, as enabled in the settings.
fn footer_lines(panel: &PanelState, context: &AppContext) -> Vec<Line<'static>> {
    let theme = &context.theme();
    let settings = &context.config.settings;
    let fg = Style::default().fg(theme.panel_fg).bg(theme.panel_bg);

    let mut footer_lines: Vec<Line> = Vec::new();
    if settings.show_status_line {
        footer_lines.push(Line::from(Span::styled(status_text(panel), fg)));
    }
    if settings.show_files_total_information {
        footer_lines.push(Line::from(Span::styled(totals_text(panel), fg)));
    }
    if settings.show_free_size {
        let free_text = free_space_text(panel.free_space);
        footer_lines.push(Line::from(Span::styled(
            format!(" {} {}", t("label_free"), free_text),
            Style::default().fg(theme.ui.success).bg(theme.panel_bg),
        )));
    }
    footer_lines
}

/// Status: highlighted entry name + size and the number of tagged entries.
fn status_text(panel: &PanelState) -> String {
    let Some(entry) = panel.entries.get(panel.cursor_index) else {
        return String::new();
    };
    let size = entry_size_text(panel, entry).unwrap_or_else(|| "[DIR]".to_string());
    format!(
        " {}  {}  {} {}",
        entry.name,
        size,
        panel.selected_paths.len(),
        t(if panel.selected_paths.len() == 1 {
            "label_tagged_one"
        } else {
            "label_tagged"
        })
    )
}

/// Number of files and folders and the total size of the files.
fn totals_text(panel: &PanelState) -> String {
    let (total_files, total_dirs, total_size) = panel.entry_totals();
    let files_label = t(if total_files == 1 {
        "label_file"
    } else {
        "label_files"
    });
    let dirs_label = t(if total_dirs == 1 {
        "label_dir"
    } else {
        "label_dirs"
    });
    format!(
        " {} {}  {} {}  {}",
        total_files,
        files_label,
        total_dirs,
        dirs_label,
        format_file_size(total_size),
    )
}

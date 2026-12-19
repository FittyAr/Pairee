use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};

use crate::app::context::AppContext;
use crate::app::state::{AppState, TransferTab, TransferViewMode};
use crate::config::localization::t;
use crate::fs::transfer::job::TransferJob;
use crate::ui::popup::centered_rect_in;

/// Rows the key help may take in the inspector footer.
const MAX_FOOTER_ROWS: usize = 3;

mod file_list;
mod inspector;
mod jobs;

/// The expanded transfer panel (and the conflict question over it) is
/// painted where its dialog is in the stack: a dialog opened over it (a
/// password prompt, an error...) is painted over it, as it has the keys.
impl crate::ui::popup::view::DialogView for crate::app::state::popup::TransferPanel {
    fn render(&self, f: &mut Frame, cx: &crate::ui::popup::view::ViewCtx<'_>) {
        render_transfer_panel(f, cx.state, cx.context);
        if let Some(ts) = &cx.state.transfer
            && ts.active_conflict_info.is_some()
            && ts.view_mode == TransferViewMode::Expanded
        {
            super::conflict_dialog::render_conflict_dialog(f, f.area(), ts, cx.theme);
        }
    }
}

pub fn render_transfer_panel(f: &mut Frame, state: &AppState, context: &AppContext) {
    let transfer_state = match &state.transfer {
        Some(ts) => ts,
        None => return,
    };

    if transfer_state.view_mode != TransferViewMode::Expanded {
        return;
    }

    let theme = &context.theme();
    let size = f.area();
    // Popup centrado: 80% ancho, 75% alto
    let popup_area = centered_rect_in(80, 75, size);

    // Clear para tapar los paneles debajo
    f.render_widget(Clear, popup_area);

    // Contenedor principal con borde redondeado
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(theme.ui.accent))
        .title(format!(" {} ", t("transfer_title")));

    let inner_area = block.inner(popup_area);
    f.render_widget(block, popup_area);

    // Dividir horizontalmente: Sidebar (30%) e Inspector (70%)
    let main_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(inner_area);

    let jobs = transfer_state.engine.queue.get_all();

    // --- 1. RENDER SIDEBAR (COL IZQUIERDA) ---
    jobs::render_jobs_sidebar(
        f,
        main_layout[0],
        transfer_state,
        &jobs,
        theme,
        Some(&state.scrollbar),
    );

    // --- 2. RENDER INSPECTOR (COL DERECHA) ---
    if jobs.is_empty() {
        let empty_p = Paragraph::new(t("transfer_no_jobs"))
            .style(
                Style::default()
                    .fg(theme.ui.secondary)
                    .add_modifier(Modifier::ITALIC),
            )
            .block(
                Block::default()
                    .borders(Borders::LEFT)
                    .border_style(Style::default().fg(theme.ui.muted)),
            );
        f.render_widget(empty_p, main_layout[1]);
        return;
    }
    let cursor_idx = transfer_state
        .queue_cursor
        .min(jobs.len().saturating_sub(1));
    if let Some(selected_job) = jobs.get(cursor_idx) {
        render_inspector(f, main_layout[1], state, context, selected_job);
    }
}

/// Header, tabs, the active tab and the actions of the selected job.
fn render_inspector(
    f: &mut Frame,
    inspector_area: Rect,
    state: &AppState,
    context: &AppContext,
    selected_job: &TransferJob,
) {
    let Some(transfer_state) = &state.transfer else {
        return;
    };
    let theme = &context.theme();
    // Aseguramos una división vertical del inspector con borde izquierdo
    let inspector_block = Block::default()
        .borders(Borders::LEFT)
        .border_style(Style::default().fg(theme.ui.muted));
    let inner_inspector = inspector_block.inner(inspector_area);
    f.render_widget(inspector_block, inspector_area);

    let footer = inspector::footer_lines(inner_inspector.width);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4), // Cabecera
            Constraint::Length(3), // Pestañas
            Constraint::Min(5),    // Contenido
            // Footer (actions): its key help wraps, so no key is cut off.
            Constraint::Length(footer.len().min(MAX_FOOTER_ROWS) as u16 + 2),
        ])
        .split(inner_inspector);

    let progress = selected_job.progress.as_ref();
    let results = &selected_job.results;

    // Header
    inspector::render_header(f, chunks[0], transfer_state, progress, selected_job, theme);

    // Tabs
    inspector::render_tabs(f, chunks[1], transfer_state.active_tab, theme);

    // Content
    match transfer_state.active_tab {
        TransferTab::FileList => file_list::render_file_list_tab(
            f,
            chunks[2],
            transfer_state,
            selected_job,
            theme,
            Some(&state.scrollbar),
        ),
        TransferTab::Options => {
            inspector::render_options_tab(f, chunks[2], transfer_state, selected_job, theme)
        }
        TransferTab::Status => {
            inspector::render_status_tab(f, chunks[2], transfer_state, progress, results, theme)
        }
        TransferTab::Log => inspector::render_log_tab(
            f,
            chunks[2],
            &selected_job.log_lines,
            theme,
            transfer_state,
            Some(&state.scrollbar),
        ),
    }

    // Footer
    inspector::render_footer(f, chunks[3], footer, theme);
}

pub fn summarize_path(path: &std::path::Path) -> String {
    if let Some(file_name) = path.file_name() {
        if let Some(parent) = path.parent()
            && let Some(parent_name) = parent.file_name()
        {
            let sep = std::path::MAIN_SEPARATOR;
            return format!(
                "..{}{}{}{}",
                sep,
                parent_name.to_string_lossy(),
                sep,
                file_name.to_string_lossy()
            );
        }
        return file_name.to_string_lossy().into_owned();
    }
    crate::fs::display_path(path)
}

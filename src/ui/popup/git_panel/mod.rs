//! Main Git panel popup rendering.
//!
//! Only reads the [`GitPanelState`] filled by the background loader; no
//! repository access happens while painting.

mod lines;

use crate::app::state::GitPanelState;
use crate::config::localization::t;
use crate::ui::popup::centered_rect_in;
use crate::ui::popup::view::{DialogView, ViewCtx};
use crate::ui::resolved_theme::ResolvedTheme;
use crate::ui::scrollbar::{self, ScrollTargetId, ScrollbarSurface, ScrollbarUiState};
use crate::ui::scrollbar::{ScrollTarget, ScrollView};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Localization keys per tab: name, empty-list message, key hints.
const TABS: [(&str, &str, &str); 5] = [
    ("git_tab_status", "git_no_changes", "git_hint_status"),
    ("git_tab_log", "git_log_empty", "git_hint_log"),
    (
        "git_tab_branches",
        "git_branches_empty",
        "git_hint_branches",
    ),
    ("git_tab_stash", "git_stash_empty", "git_hint_stash"),
    ("git_tab_tags", "git_tags_empty", "git_hint_tags"),
];

/// Rows the key help may take at the bottom of the panel.
const MAX_HINT_ROWS: usize = 4;

fn tab_keys(tab: usize) -> (&'static str, &'static str, &'static str) {
    TABS[tab.min(TABS.len() - 1)]
}

impl DialogView for GitPanelState {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size, scrollbar, loader) =
            (cx.theme, cx.area, cx.scrollbar(), &cx.state.git_panel);
        let panel = self;
        let loading = loader.is_loading(&panel.repo_path);
        let area = centered_rect_in(85, 88, size);
        f.render_widget(Clear, area);
        let marker = if loader.is_working(&panel.repo_path) {
            Some("git_panel_working")
        } else {
            loading.then_some("panel_loading")
        };
        let block = frame_block(panel, marker, theme);
        let inner = block.inner(area);
        f.render_widget(block, area);

        // The key help wraps between its entries, so no key is cut off.
        let hint_key = match tab_keys(panel.active_tab).2 {
            "git_hint_log" if panel.log_ref.is_some() => "git_hint_log_other",
            // Abort is offered only while there is something to abort.
            "git_hint_status" if panel.operation.is_some() => "git_hint_status_operation",
            key => key,
        };
        let hints: Vec<Line> = crate::ui::wrap::wrap_key_hints(&t(hint_key), inner.width.into())
            .into_iter()
            .map(|hint| Line::from(Span::styled(hint, Style::default().fg(theme.ui.warning))))
            .collect();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),                                     // tab header
                Constraint::Length(1),                                     // separator
                Constraint::Min(3),                                        // content
                Constraint::Length(hints.len().min(MAX_HINT_ROWS) as u16), // hint bar
            ])
            .split(inner);

        render_tab_header(f, chunks[0], panel, theme);
        f.render_widget(
            crate::ui::popup::kit::separator(
                inner.width,
                crate::ui::popup::kit::fg(theme.ui.muted),
            ),
            chunks[1],
        );
        let settings = &cx.context.config.settings;
        let log_view = lines::LogView {
            refs: settings.git_view.log_refs,
            graph: settings.git_view.log_graph,
        };
        render_content(f, chunks[2], (panel, log_view), loading, theme, scrollbar);
        f.render_widget(Paragraph::new(hints), chunks[3]);
    }
}

/// Border with "Git: <repo> [<branch>]" and a busy marker (localization key).
fn frame_block(
    panel: &GitPanelState,
    marker: Option<&str>,
    theme: &ResolvedTheme,
) -> Block<'static> {
    let repo_name = panel
        .repo_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?");
    let mut title = format!(" Git: {} [{}] ", repo_name, panel.current_branch);
    if let Some(operation) = operation_label(panel) {
        title.push_str(&operation);
        title.push(' ');
    }
    if let Some(marker) = marker {
        title.push_str(&t(marker));
        title.push(' ');
    }
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.ui.accent))
        .title(Span::styled(
            title,
            Style::default()
                .fg(theme.ui.accent)
                .add_modifier(Modifier::BOLD),
        ))
        .style(Style::default().bg(theme.popup_bg))
}

/// "MERGING (2 conflicts)" while an operation waits for the user.
fn operation_label(panel: &GitPanelState) -> Option<String> {
    use crate::git::outcome::PendingOperation as Op;
    let key = match panel.operation? {
        Op::Merge => "git_state_merge",
        Op::CherryPick => "git_state_cherry_pick",
        Op::Revert => "git_state_revert",
        Op::Rebase => "git_state_rebase",
    };
    let conflicts = panel
        .status_entries
        .iter()
        .filter(|e| e.kind == crate::git::status::StatusKind::Conflicted)
        .count();
    Some(if conflicts == 0 {
        t(key)
    } else {
        let count = t("git_state_conflicts").replace("{}", &conflicts.to_string());
        format!("{} ({count})", t(key))
    })
}

fn render_tab_header(f: &mut Frame, area: Rect, panel: &GitPanelState, theme: &ResolvedTheme) {
    let active_tab = panel.active_tab;
    let spans: Vec<Span> = TABS
        .iter()
        .enumerate()
        .map(|(i, (name, _, _))| {
            let style = if i == active_tab {
                theme.selection().add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.popup_fg)
            };
            // The Log tab names the branch or tag it shows when that is
            // not the checked-out one.
            let label = match (&panel.log_ref, *name) {
                (Some(log_ref), "git_tab_log") => t("git_tab_log_of")
                    .replace("{}", &crate::text_width::truncate_to_width(log_ref, 24)),
                _ => t(name),
            };
            Span::styled(format!("  [ {label} ]  "), style)
        })
        .collect();
    // Tab / Shift+Tab walk the tabs.
    let labels: Vec<String> = spans.iter().map(|s| s.content.to_string()).collect();
    let keys = (0..labels.len())
        .map(|i| {
            crate::ui::popup::kit::mouse::presses(
                i as i64 - active_tab as i64,
                crossterm::event::KeyCode::Tab,
                crossterm::event::KeyCode::BackTab,
            )
        })
        .collect();
    crate::ui::popup::kit::mouse::span_buttons(area, &labels, (0, false), keys);
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// Rows of the active tab, its scrollbar, or the empty / loading notice.
fn render_content(
    f: &mut Frame,
    area: Rect,
    (panel, log_view): (&GitPanelState, lines::LogView),
    loading: bool,
    theme: &ResolvedTheme,
    scrollbar: Option<&ScrollbarUiState>,
) {
    let height = area.height as usize;
    let cursor = panel.cursor_idx;
    let offset = crate::ui::scrollbar::follow_scroll(cursor, panel.scroll, height);
    let rows: Vec<Line> = match panel.active_tab {
        0 => lines::render_status_lines(&panel.status_entries, cursor, offset, height, theme),
        1 => lines::render_log_lines(
            &panel.log_entries,
            (cursor, offset, height),
            log_view,
            theme,
        ),
        2 => lines::render_branch_lines(&panel.branch_entries, cursor, offset, height, theme),
        3 => lines::render_stash_lines(&panel.stash_entries, cursor, offset, height, theme),
        4 => lines::render_tag_lines(&panel.tag_entries, cursor, offset, height, theme),
        _ => Vec::new(),
    };
    if rows.is_empty() {
        let failed = panel
            .status_error
            .as_ref()
            .filter(|_| panel.active_tab == 0);
        let (notice, color) = if loading {
            (t("panel_loading"), theme.ui.muted)
        } else if let Some(error) = failed {
            (t("git_status_failed").replace("{}", error), theme.ui.danger)
        } else {
            (t(tab_keys(panel.active_tab).1), theme.ui.muted)
        };
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("  {}", notice),
                Style::default().fg(color),
            )),
            area,
        );
        return;
    }
    f.render_widget(Paragraph::new(rows), area);
    crate::ui::popup::kit::mouse::list_rows(area, offset, panel.tab_len(panel.active_tab), cursor);
    scrollbar::render_vertical_right(
        f,
        area,
        ScrollView {
            content_len: panel.tab_len(panel.active_tab),
            viewport_len: height,
            offset,
        },
        theme,
        ScrollTarget {
            surface: ScrollbarSurface::Popup,
            hits: scrollbar,
            id: ScrollTargetId::GitList,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_harness::Harness;

    #[test]
    fn the_key_help_of_every_tab_is_shown_whole() {
        let mut h = Harness::builder().size(150, 44).build();
        for tab in 0..TABS.len() {
            let repo = h.root().to_path_buf();
            h.state.dialogs.push(GitPanelState::empty(&repo, tab, 0));
            let screen = h.screen_text();
            for entry in t(tab_keys(tab).2).split("  ") {
                assert!(
                    screen.contains(entry.trim()),
                    "{entry:?} missing:\n{screen}"
                );
            }
            h.state.dialogs.pop();
        }
    }
}

//! Render the keyboard-shortcuts modal.

use crate::app::shortcuts::model::{ContextTab, ShortcutRow};
use crate::app::shortcuts::state::{Mode, ShortcutsState};
use crate::config::localization::t;
use crate::keybindings::catalog::Category;
use crate::ui::popup::centered_rect_fixed;
use crate::ui::popup::kit::{ListPopup, Scroll, fg};
use crate::ui::popup::view::{DialogView, ViewCtx};
use crate::ui::resolved_theme::ResolvedTheme;
use crate::ui::text_width::truncate_to_width;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
};

/// Columns of the chords column.
const CHORDS_WIDTH: usize = 30;

impl DialogView for ShortcutsState {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, area) = (cx.theme, cx.area);
        let s = self;
        let (rows, cursor) = list_rows(s, theme);
        let items = row_items(s);
        let area = centered_rect_fixed(area.width * 9 / 10, area.height * 17 / 20, area);
        ListPopup {
            area,
            title: format!(" {} ", t("shortcuts_title")),
            border: theme.ui.accent,
            empty: Some(t("shortcuts_empty")),
            header: header(s, theme),
            rows,
            cursor,
            scroll: Scroll::Centered,
            hint: Some(format!(
                "{}\n{}",
                t("shortcuts_hint"),
                t("shortcuts_legend")
            )),
            scrollbar: None,
        }
        .render_items(f, theme, Some((&items, s.cursor)));
        // After the frame, which records the dialog body under everything.
        register_tabs(s, area);
    }
}

/// Item index of each drawn row (`None` for category headings), in the
/// order [`list_rows`] draws them.
fn row_items(s: &ShortcutsState) -> Vec<Option<usize>> {
    let mut items = Vec::new();
    let mut category: Option<Category> = None;
    for (i, row) in s.visible().into_iter().enumerate() {
        if category != Some(row.category) {
            category = Some(row.category);
            items.push(None);
        }
        items.push(Some(i));
    }
    items
}

/// The context tabs on the first header row: Tab / Shift+Tab walk them.
fn register_tabs(s: &ShortcutsState, area: Rect) {
    use crate::ui::popup::kit::mouse;
    let row = area.inner(ratatui::layout::Margin::new(1, 1));
    let current = ContextTab::ALL
        .iter()
        .position(|tab| *tab == s.tab)
        .unwrap_or(0);
    let labels: Vec<String> = ContextTab::ALL
        .iter()
        .map(|tab| format!("  {}  ", t(tab.label_key())))
        .collect();
    let keys = (0..labels.len())
        .map(|i| {
            mouse::presses(
                i as i64 - current as i64,
                crossterm::event::KeyCode::Tab,
                crossterm::event::KeyCode::BackTab,
            )
        })
        .collect();
    mouse::span_buttons(row, &labels, (0, false), keys);
}

/// Context tabs and preset, the mode line and the feedback line.
fn header(s: &ShortcutsState, theme: &ResolvedTheme) -> Vec<Line<'static>> {
    let mut tabs: Vec<Span> = ContextTab::ALL
        .iter()
        .map(|tab| {
            let label = t(tab.label_key());
            if *tab == s.tab {
                Span::styled(
                    format!(" [{label}] "),
                    fg(theme.ui.accent).add_modifier(Modifier::BOLD),
                )
            } else {
                Span::raw(format!("  {label}  "))
            }
        })
        .collect();
    tabs.push(Span::styled(
        format!("   {} ◂ {} ▸", t("shortcuts_preset"), s.preset),
        fg(theme.ui.warning),
    ));
    vec![
        Line::from(tabs),
        Line::from(mode_line(s)),
        Line::from(Span::styled(
            s.message.clone().unwrap_or_default(),
            fg(theme.ui.warning),
        )),
    ]
}

fn mode_line(s: &ShortcutsState) -> String {
    match &s.mode {
        Mode::Browse => match &s.key_filter {
            Some(chord) => t("shortcuts_key_filter").replace("{}", chord),
            None => format!("> {}", s.query.text()),
        },
        Mode::Capture { add, keys } => {
            let key = if *add {
                "shortcuts_capture_add"
            } else {
                "shortcuts_capture"
            };
            let typed = if keys.is_empty() {
                "…".to_string()
            } else {
                keys.join(" ")
            };
            t(key).replace("{}", &typed)
        }
        Mode::ConfirmReplace { chord, owner, .. } => t("shortcuts_conflict")
            .replacen("{}", chord, 1)
            .replacen("{}", owner, 1),
        Mode::KeySearch => t("shortcuts_key_search"),
        Mode::Export { name } => format!("{} {}", t("shortcuts_export_prompt"), name.text()),
        Mode::ConfirmResetAll => t("shortcuts_reset_all_confirm").replace("{}", &s.preset),
    }
}

/// Visible rows under category headings, and the line of the cursor row.
fn list_rows(s: &ShortcutsState, theme: &ResolvedTheme) -> (Vec<(String, Style)>, usize) {
    let heading = fg(theme.ui.muted).add_modifier(Modifier::BOLD);
    let mut lines = Vec::new();
    let mut cursor_line = 0;
    let mut category: Option<Category> = None;
    for (i, row) in s.visible().into_iter().enumerate() {
        if category != Some(row.category) {
            category = Some(row.category);
            lines.push((format!(" ── {}", t(row.category.label_key())), heading));
        }
        if i == s.cursor {
            cursor_line = lines.len();
        }
        let style = if row.chords.is_empty() {
            fg(theme.ui.muted)
        } else {
            theme.popup_fg()
        };
        lines.push((row_text(row), style));
    }
    (lines, cursor_line)
}

fn row_text(row: &ShortcutRow) -> String {
    let chords = if row.chords.is_empty() {
        t("shortcuts_unbound")
    } else {
        row.chords.join(", ")
    };
    let chords = truncate_to_width(&chords, CHORDS_WIDTH);
    let origin = match (&row.plugin, row.user) {
        (_, true) => format!("  ({})", t("shortcuts_origin_user")),
        (Some(plugin), false) => format!("  ({plugin})"),
        (None, false) => String::new(),
    };
    format!(
        " {} {chords:<CHORDS_WIDTH$} {}{origin}",
        row.mark(),
        row.label
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_chord_lists_are_clipped() {
        assert_eq!(truncate_to_width("F5", 4), "F5");
        assert_eq!(truncate_to_width("abcdef", 4), "abc…");
    }
}

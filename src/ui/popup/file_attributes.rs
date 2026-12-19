//! The Attributes dialog (Ctrl+A): what the entry is (owner, group, dates),
//! the read-only flag, the permission boxes and the octal mode, which the
//! boxes follow.

use super::centered_rect_fixed;
use crate::app::input_popup::file_attributes::shown_mode;
use crate::app::state::popup::FileAttributesDialog;
use crate::app::state::popup::attr_grid::{AttrFocus, READONLY_ROW, bit_at, columns};
use crate::config::localization::t;
use crate::ui::popup::kit;
use crate::ui::popup::view::{DialogView, ViewCtx};
use crate::ui::resolved_theme::ResolvedTheme;
use crate::ui::text_width::{display_width, pad_to_width};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};
use std::time::SystemTime;

/// Narrowest the dialog gets.
const MIN_WIDTH: u16 = 64;

/// Row labels of the boxes (owner, group, others, special bits).
const ROW_KEYS: [&str; 4] = [
    "attrs_row_owner",
    "attrs_row_group",
    "attrs_row_others",
    "attrs_row_special",
];
/// Column titles of the boxes.
const COL_KEYS: [&str; 3] = ["attrs_col_read", "attrs_col_write", "attrs_col_exec"];
/// Names of the special bits, after their boxes.
const SPECIAL_KEYS: [&str; 3] = ["attrs_setuid", "attrs_setgid", "attrs_sticky"];

/// A box that can be clicked: where it is drawn and what it is.
struct BoxHit {
    line: usize,
    x: u16,
    width: u16,
    item: AttrFocus,
}

impl DialogView for FileAttributesDialog {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let theme = cx.theme;
        let mut lines = info_lines(self);
        let mut hits = Vec::new();
        lines.push(Line::default());
        hits.push(BoxHit {
            line: lines.len(),
            x: 1,
            width: display_width(&t("attrs_readonly")) as u16 + 4,
            item: AttrFocus::new(READONLY_ROW, 0),
        });
        lines.push(Line::from(vec![
            Span::raw(" "),
            check(self.attrs.readonly, self.focus.row == READONLY_ROW, theme),
            Span::raw(format!(" {}", t("attrs_readonly"))),
        ]));
        if self.attrs.has_mode {
            lines.push(Line::default());
            permission_lines(self, theme, &mut lines, &mut hits);
            lines.push(Line::default());
            let label = pad_to_width(&t("attrs_octal"), label_width());
            lines.push(Line::from(format!(" {label}> {}", self.mode_input)));
            lines.push(match &self.notice {
                Some(notice) => {
                    Line::styled(format!(" {notice}"), Style::default().fg(theme.ui.error))
                }
                None => Line::default(),
            });
        } else {
            lines.push(Line::default());
        }
        lines.push(Line::styled(
            format!(" {}", t("attrs_hint")),
            Style::default().fg(theme.ui.muted),
        ));

        let widest = lines.iter().map(Line::width).max().unwrap_or(0) as u16 + 3;
        let area = centered_rect_fixed(widest.max(MIN_WIDTH), lines.len() as u16 + 2, cx.area);
        f.render_widget(Clear, area);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.popup_border))
            .title(t("prompt_attributes_title"))
            .style(Style::default().bg(theme.popup_bg));
        let paragraph = Paragraph::new(lines)
            .block(block)
            .style(Style::default().fg(theme.popup_fg));
        f.render_widget(paragraph, area);
        register_clicks(area, self.focus, &hits);
    }
}

/// Width of the labels of the information lines (and of the octal mode).
fn label_width() -> usize {
    [
        "attrs_name",
        "attrs_path",
        "attrs_size",
        "attrs_owner",
        "attrs_group",
        "attrs_links",
        "attrs_modified",
        "attrs_accessed",
        "attrs_created",
        "attrs_octal",
    ]
    .iter()
    .map(|key| display_width(&t(key)))
    .max()
    .unwrap_or(0)
        + 1
}

/// Name, path, size, owner, group, links and the three dates.
fn info_lines(dialog: &FileAttributesDialog) -> Vec<Line<'static>> {
    let attrs = &dialog.attrs;
    let name = attrs.path.file_name().map_or_else(
        || attrs.path.to_string_lossy().to_string(),
        |n| n.to_string_lossy().to_string(),
    );
    let mut rows = vec![
        ("attrs_name", name),
        ("attrs_path", attrs.path.to_string_lossy().to_string()),
        (
            "attrs_size",
            t("attrs_size_bytes").replacen("{}", &attrs.size.to_string(), 1),
        ),
        ("attrs_owner", attrs.owner.clone()),
    ];
    if let Some(group) = &attrs.group {
        rows.push(("attrs_group", group.clone()));
    }
    rows.extend([
        ("attrs_links", attrs.nlinks.to_string()),
        ("attrs_modified", time_text(attrs.modified)),
        ("attrs_accessed", time_text(attrs.accessed)),
        ("attrs_created", time_text(attrs.created)),
    ]);
    let width = label_width();
    std::iter::once(Line::default())
        .chain(
            rows.into_iter().map(|(key, value)| {
                Line::from(format!(" {}{value}", pad_to_width(&t(key), width)))
            }),
        )
        .collect()
}

fn time_text(time: Option<SystemTime>) -> String {
    time.map_or_else(
        || t("info_na"),
        |time| {
            let local: chrono::DateTime<chrono::Local> = time.into();
            local.format("%Y-%m-%d %H:%M:%S").to_string()
        },
    )
}

/// `[x]` / `[ ]`, in the selection colors when it has the focus.
fn check(on: bool, focused: bool, theme: &ResolvedTheme) -> Span<'static> {
    let text = if on { "[x]" } else { "[ ]" };
    if focused {
        Span::styled(text, theme.selection())
    } else {
        Span::raw(text)
    }
}

/// The column titles, then a line of boxes for owner, group, others and
/// the special bits.
fn permission_lines(
    dialog: &FileAttributesDialog,
    theme: &ResolvedTheme,
    lines: &mut Vec<Line<'static>>,
    hits: &mut Vec<BoxHit>,
) {
    let row_width = ROW_KEYS
        .iter()
        .map(|k| display_width(&t(k)))
        .max()
        .unwrap_or(0)
        + 2;
    let col_widths: Vec<usize> = (0..3)
        .map(|c| display_width(&t(COL_KEYS[c])).max(4 + display_width(&t(SPECIAL_KEYS[c]))) + 2)
        .collect();
    let mut header = vec![Span::raw(format!(" {}", " ".repeat(row_width)))];
    for (c, width) in col_widths.iter().enumerate() {
        header.push(Span::styled(
            pad_to_width(&t(COL_KEYS[c]), *width),
            Style::default().fg(theme.ui.accent),
        ));
    }
    lines.push(Line::from(header));
    let mode = shown_mode(dialog);
    for (r, key) in ROW_KEYS.iter().enumerate() {
        let row = r + 1;
        let mut spans = vec![Span::raw(format!(" {}", pad_to_width(&t(key), row_width)))];
        let mut x = 1 + row_width;
        for (col, width) in col_widths.iter().enumerate().take(columns(row)) {
            let bit = bit_at(row, col).unwrap_or(0);
            let focused = dialog.focus == AttrFocus::new(row, col);
            spans.push(check(mode & bit != 0, focused, theme));
            let name = if row == ROW_KEYS.len() {
                format!(" {}", t(SPECIAL_KEYS[col]))
            } else {
                String::new()
            };
            spans.push(Span::raw(pad_to_width(&name, width - 3)));
            hits.push(BoxHit {
                line: lines.len(),
                x: x as u16,
                width: (3 + display_width(&name)) as u16,
                item: AttrFocus::new(row, col),
            });
            x += width;
        }
        lines.push(Line::from(spans));
    }
}

/// A click on a box moves the focus there and toggles it.
fn register_clicks(area: Rect, focus: AttrFocus, hits: &[BoxHit]) {
    let inner = area.inner(ratatui::layout::Margin::new(1, 1));
    for hit in hits {
        let y = inner.y + hit.line as u16;
        if y >= inner.bottom() {
            continue;
        }
        let mut keys: Vec<KeyEvent> = focus
            .path_to(hit.item)
            .into_iter()
            .map(|code| KeyEvent::new(code, KeyModifiers::NONE))
            .collect();
        keys.push(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE));
        let x = inner.x + hit.x;
        let width = hit.width.min(inner.right().saturating_sub(x));
        kit::mouse::keys(Rect::new(x, y, width, 1), keys);
    }
}

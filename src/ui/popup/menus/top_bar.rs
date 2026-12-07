//! Rendering of the top navigation dropdown menu and cascading submenus.

use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::ui::menu::MenuItemData;
use crate::ui::resolved_theme::ResolvedTheme;
use crate::ui::text_width::{display_width, fit_to_width, pad_to_width};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Which menu, item, submenu and submenu item are open / focused.
#[derive(Debug, Clone, Copy)]
pub struct MenuFocus {
    pub menu: usize,
    pub item: Option<usize>,
    pub submenu: Option<usize>,
    pub sub_item: Option<usize>,
}

/// Display columns of a drop-down's rows: ` • ` marker, label, a space,
/// shortcut, a space, inside the box's borders.
#[derive(Debug, Clone, Copy)]
struct Columns {
    label: usize,
    shortcut: usize,
}

/// The active marker (` • `).
const MARKER: usize = 3;
/// Narrowest label / shortcut columns, so short menus keep a steady size.
const MIN_LABEL: usize = 24;
const MIN_SHORTCUT: usize = 6;

impl Columns {
    /// Wide enough for every label and shortcut of `items` (translations
    /// and keymaps vary), but at most `max_width` with the borders: the
    /// labels give way, never the shortcuts.
    fn fit(items: &[MenuItemData], max_width: u16) -> Self {
        let widest = |width: fn(&MenuItemData) -> usize| items.iter().map(width).max().unwrap_or(0);
        let label = widest(label_width).max(MIN_LABEL);
        let shortcut = widest(|item| display_width(&item.shortcut)).max(MIN_SHORTCUT);
        let room = usize::from(max_width).saturating_sub(2 + MARKER + 1 + shortcut + 1);
        Self {
            label: label.min(room),
            shortcut,
        }
    }

    /// Columns inside the borders.
    fn inner(self) -> usize {
        MARKER + self.label + 1 + self.shortcut + 1
    }

    /// Width of the box, borders included.
    fn width(self) -> u16 {
        u16::try_from(self.inner() + 2).unwrap_or(u16::MAX)
    }
}

fn label_width(item: &MenuItemData) -> usize {
    display_width(&crate::ui::hotkey::parse_hotkey(&item.label).clean_text)
}

pub fn render_top_dropdown(
    f: &mut Frame,
    theme: &ResolvedTheme,
    size: Rect,
    (state, context): (&AppState, &AppContext),
    focus: MenuFocus,
) {
    // Without an item only the top menu bar is active: no drop-down.
    let Some(item) = focus.item else {
        return;
    };
    let items_of = |menu| {
        crate::ui::menu::get_menu_items(menu, state, &context.resolver, &context.config.settings)
    };
    // Each drop-down opens under its title (the bar is the first row).
    let x = crate::ui::menu::title_cells(Rect { height: 1, ..size })
        .get(focus.menu)
        .map_or(0, |cell| cell.x);
    let items = items_of(focus.menu);
    let columns = Columns::fit(&items, size.width);
    let width = columns.width();
    // A drop-down that would leave the screen moves left to fit.
    let x = x.min(size.width.saturating_sub(width));
    let rect = Rect::new(x, 1, width, (items.len() + 2) as u16).intersection(size);
    // While a submenu is open its parent row is highlighted differently.
    let parent = Style::default()
        .bg(theme.ui.link)
        .fg(theme.ui.strong)
        .add_modifier(Modifier::BOLD);
    let highlight = match focus.submenu {
        Some(_) => (item, parent),
        None => (item, selected(theme)),
    };
    render_box(f, rect, (focus.menu, &items, columns), highlight, theme);

    if let (Some(sub), Some(sub_item)) = (focus.submenu, focus.sub_item) {
        let sub_items = items_of(sub);
        let sub_columns = Columns::fit(&sub_items, size.width);
        let sub_width = sub_columns.width();
        let mut sub_x = x + width;
        if sub_x + sub_width > size.width {
            sub_x = x.saturating_sub(sub_width);
        }
        let sub_y = item as u16 + 2;
        let sub_rect =
            Rect::new(sub_x, sub_y, sub_width, (sub_items.len() + 2) as u16).intersection(size);
        render_box(
            f,
            sub_rect,
            (sub, &sub_items, sub_columns),
            (sub_item, selected(theme)),
            theme,
        );
    }
}

fn selected(theme: &ResolvedTheme) -> Style {
    theme.selection().add_modifier(Modifier::BOLD)
}

/// Draws the `items` of menu `menu` in a bordered box, row `highlight.0` in
/// style `highlight.1`, and records the rows for the mouse.
fn render_box(
    f: &mut Frame,
    rect: Rect,
    (menu, items, columns): (usize, &[MenuItemData], Columns),
    (highlight_row, highlight): (usize, Style),
    theme: &ResolvedTheme,
) {
    crate::ui::popup::popup_body(rect);
    let rows = rect.inner(ratatui::layout::Margin::new(1, 1));
    for (row, item) in items.iter().enumerate() {
        let y = rows.y + row as u16;
        if !item.is_separator && y < rows.bottom() {
            crate::ui::hit::register(
                Rect::new(rows.x, y, rows.width, 1),
                crate::ui::hit::HitTarget::MenuItem { menu, row },
            );
        }
    }
    f.render_widget(Clear, rect);
    let normal = theme.popup_fg();
    let lines: Vec<Line> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_cursor = i == highlight_row;
            item_line(
                item,
                (if is_cursor { highlight } else { normal }, is_cursor),
                columns,
                theme,
            )
        })
        .collect();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.popup_border))
        .style(Style::default().bg(theme.popup_bg));
    f.render_widget(Paragraph::new(lines).block(block), rect);
}

/// One drop-down row: active marker, label with its hotkey, shortcut.
fn item_line(
    item: &MenuItemData,
    (base, is_cursor): (Style, bool),
    columns: Columns,
    theme: &ResolvedTheme,
) -> Line<'static> {
    if item.is_separator {
        let rule = "─".repeat(columns.inner().saturating_sub(2));
        return Line::from(Span::styled(format!(" {rule} "), base));
    }
    let hotkey = if is_cursor {
        base.fg(theme.ui.warning)
    } else {
        base.fg(theme.ui.warning).add_modifier(Modifier::BOLD)
    };
    let marker = if item.active { "•" } else { " " };
    let mut spans = vec![Span::styled(format!(" {} ", marker), base)];
    let label_len = label_width(item);
    if label_len <= columns.label {
        spans.extend(crate::ui::hotkey::render_hotkey_spans(
            &item.label,
            base,
            hotkey,
        ));
        spans.push(Span::styled(" ".repeat(columns.label - label_len), base));
    } else {
        // Only on a screen too narrow for the label.
        let clean = crate::ui::hotkey::parse_hotkey(&item.label).clean_text;
        spans.push(Span::styled(fit_to_width(&clean, columns.label), base));
    }
    spans.push(Span::styled(
        format!(" {} ", pad_to_width(&item.shortcut, columns.shortcut)),
        base,
    ));
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(item: &MenuItemData, columns: Columns) -> String {
        let line = item_line(
            item,
            (Style::default(), false),
            columns,
            &ResolvedTheme::default(),
        );
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    fn items(rows: &[(&str, &str)]) -> Vec<MenuItemData> {
        rows.iter()
            .map(|(label, shortcut)| MenuItemData::new((*label).into(), shortcut, false))
            .collect()
    }

    #[test]
    fn shortcut_column_lines_up_with_wide_labels() {
        let rows = items(&[("&Copiar", "Ctrl+X"), ("&日本語メニュー", "Ctrl+X")]);
        let columns = Columns::fit(&rows, 80);
        let width = |item: &MenuItemData| display_width(&text(item, columns));
        assert_eq!(width(&rows[0]), width(&rows[1]));
        assert_eq!(width(&rows[0]), columns.inner());
    }

    #[test]
    fn long_shortcuts_and_labels_are_shown_whole() {
        let rows = items(&[
            ("&Sort modes", "Ctrl+F12"),
            ("&Panel On/Off", "Ctrl+F1"),
            ("C&onnect to server...", "Ctrl+Alt+r"),
            (
                "Deshacer: Borrar definitivamente «informe.txt»",
                "Alt+Backspace",
            ),
        ]);
        let columns = Columns::fit(&rows, 120);
        for item in &rows {
            let row = text(item, columns);
            let label = crate::ui::hotkey::parse_hotkey(&item.label).clean_text;
            assert!(row.contains(&label), "{row:?}");
            assert!(row.trim_end().ends_with(&item.shortcut), "{row:?}");
            assert_eq!(display_width(&row), columns.inner(), "{row:?}");
        }
        let rule = text(&MenuItemData::separator(), columns);
        assert_eq!(display_width(&rule), columns.inner());
    }

    #[test]
    fn a_narrow_screen_cuts_labels_and_keeps_shortcuts() {
        let rows = items(&[(
            "Deshacer: Borrar definitivamente «informe.txt»",
            "Alt+Backspace",
        )]);
        let columns = Columns::fit(&rows, 40);
        assert_eq!(columns.width(), 40);
        let row = text(&rows[0], columns);
        assert!(row.contains("Deshacer: Borrar de…"), "{row:?}");
        assert!(row.trim_end().ends_with("Alt+Backspace"), "{row:?}");
    }
}

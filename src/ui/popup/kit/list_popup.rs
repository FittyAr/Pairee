//! Bordered list popup with a highlighted cursor row, optional header lines,
//! a hint line and an optional scrollbar (history lists, tree view, folder
//! comparison, task list...).

use super::{fg, frame_in};
use crate::ui::resolved_theme::ResolvedTheme;
use crate::ui::scrollbar::{self, ScrollTargetId, ScrollbarSurface, ScrollbarUiState};
use crate::ui::scrollbar::{ScrollTarget, ScrollView};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

/// How the visible window follows the cursor.
#[derive(Debug, Clone, Copy)]
pub enum Scroll {
    /// Cursor centered, never scrolling past the end (with a scrollbar).
    Centered,
    /// Cursor kept half a page from the top.
    HalfPage,
}

/// A centered box for a list of `rows` entries up to `width` columns wide
/// (plus borders), at least 5 and at most `max_height` rows tall. It is as
/// wide as `title` too, so the title is never cut; never wider than the
/// screen.
pub fn list_area(screen: Rect, title: &str, width: usize, rows: usize, max_height: u16) -> Rect {
    let width = width.max(crate::ui::text_width::display_width(title));
    let width = u16::try_from(width)
        .unwrap_or(u16::MAX)
        .saturating_add(4)
        .min(screen.width.saturating_sub(4));
    let height = (rows as u16 + 2)
        .clamp(5, max_height)
        .min(screen.height.saturating_sub(4));
    crate::ui::popup::centered_rect_fixed(width, height, screen)
}

/// [`list_area`] for a list with a `hint` under it: wide enough for the
/// hint's longest line, and tall enough for the blank line and the hint.
pub fn list_area_with_hint(
    screen: Rect,
    title: &str,
    width: usize,
    rows: usize,
    hint: &str,
    max_height: u16,
) -> Rect {
    let hint_width = hint
        .lines()
        .map(crate::ui::text_width::display_width)
        .max()
        .unwrap_or(0);
    let hint_rows = 1 + hint.lines().count();
    list_area(
        screen,
        title,
        width.max(hint_width),
        rows + hint_rows,
        max_height,
    )
}

/// `" >  item "` for the cursor row, `"    item "` otherwise.
pub fn marked(item: &str, is_cursor: bool) -> String {
    format!(" {}  {} ", if is_cursor { ">" } else { " " }, item)
}

pub struct ListPopup<'a> {
    pub area: Rect,
    pub title: String,
    pub border: Color,
    /// Shown instead of the rows when there are none (the header and the
    /// hint stay).
    pub empty: Option<String>,
    /// Lines above the rows (column titles, filter line...).
    pub header: Vec<Line<'static>>,
    /// Every row with its unfocused style.
    pub rows: Vec<(String, Style)>,
    pub cursor: usize,
    pub scroll: Scroll,
    /// Dim help under the list (after a blank line), one row per line.
    pub hint: Option<String>,
    /// Scrollbar hit-testing state and target, when the list has a scrollbar.
    pub scrollbar: Option<(Option<&'a ScrollbarUiState>, ScrollTargetId)>,
}

impl ListPopup<'_> {
    pub fn render(self, f: &mut Frame, theme: &ResolvedTheme) {
        self.render_items(f, theme, None);
    }

    /// Like [`Self::render`] for rows that are not all items (category
    /// headings): `items` gives each row's item index, `None` for the
    /// others, and the item under the cursor.
    pub fn render_items(
        self,
        f: &mut Frame,
        theme: &ResolvedTheme,
        items: Option<(&[Option<usize>], usize)>,
    ) {
        let inner = frame_in(f, self.area, self.title, fg(self.border), theme);
        if self.rows.is_empty()
            && let Some(empty) = self.empty
        {
            // The header (filter line, tabs) and the hint stay, so it is
            // clear why nothing is listed and how to get back.
            let mut lines = self.header;
            lines.push(Line::from(Span::styled(empty, theme.popup_fg())));
            lines.extend(hint_lines(self.hint, theme));
            f.render_widget(Paragraph::new(lines).style(theme.popup_fg()), inner);
            return;
        }
        // A blank line, then the hint (one row per line of it).
        let hint_rows = self
            .hint
            .as_ref()
            .map_or(0, |h| 1 + h.lines().count() as u16);
        let reserved = hint_rows + self.header.len() as u16;
        let height = inner.height.saturating_sub(reserved) as usize;
        let start = match self.scroll {
            Scroll::Centered => scrollbar::centered_scroll(self.cursor, self.rows.len(), height),
            Scroll::HalfPage => self.cursor.saturating_sub(height / 2),
        };
        let total = self.rows.len();
        let selected = theme.selection().add_modifier(Modifier::BOLD);
        let mut lines = self.header;
        lines.extend(
            self.rows
                .into_iter()
                .enumerate()
                .skip(start)
                .take(height)
                .map(|(i, (text, style))| {
                    let style = if i == self.cursor { selected } else { style };
                    Line::from(Span::styled(text, style))
                }),
        );
        lines.extend(hint_lines(self.hint, theme));
        f.render_widget(Paragraph::new(lines).style(theme.popup_fg()), inner);
        let header = reserved - hint_rows;
        let rows_area = Rect {
            y: inner.y + header,
            height: (height as u16).min(inner.height.saturating_sub(header)),
            ..inner
        };
        match items {
            None => super::mouse::list_rows(rows_area, start, total, self.cursor),
            Some((items, cursor_item)) => {
                for (y, line) in (rows_area.y..rows_area.bottom()).zip(start..total) {
                    if let Some(Some(item)) = items.get(line) {
                        let row = Rect::new(rows_area.x, y, rows_area.width, 1);
                        super::mouse::list_item(row, (*item, cursor_item), &[]);
                    }
                }
            }
        }

        if let Some((hits, id)) = self.scrollbar {
            scrollbar::render_vertical_right(
                f,
                inner,
                ScrollView {
                    content_len: total,
                    viewport_len: height,
                    offset: start,
                },
                theme,
                ScrollTarget {
                    surface: ScrollbarSurface::Popup,
                    hits,
                    id,
                },
            );
        }
    }
}

/// A blank line, then the dim `hint` (one row per line of it).
fn hint_lines(hint: Option<String>, theme: &ResolvedTheme) -> Vec<Line<'static>> {
    let Some(hint) = hint else {
        return Vec::new();
    };
    std::iter::once(Line::from(""))
        .chain(
            hint.lines()
                .map(|l| Line::from(Span::styled(l.to_string(), fg(theme.ui.muted)))),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_box_is_as_wide_as_its_title_within_the_screen() {
        let screen = Rect::new(0, 0, 100, 30);
        let title = " Elegir el plugin en desarrollo activo ";
        let area = list_area(screen, title, 20, 3, 15);
        assert!(
            usize::from(area.width) >= title.chars().count() + 2,
            "the title fits between the corners: {area:?}"
        );
        // Entries wider than the title still decide.
        assert_eq!(list_area(screen, " T ", 40, 3, 15).width, 44);
        // Never wider than the screen.
        let narrow = Rect::new(0, 0, 30, 30);
        assert!(list_area(narrow, title, 20, 3, 15).width <= 26);
    }
}

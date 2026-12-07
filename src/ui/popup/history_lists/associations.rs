use crate::app::state::popup::FileAssociationsDialog;
use crate::config::localization::t;
use crate::ui::popup::centered_rect_in;
use crate::ui::popup::view::{DialogView, ViewCtx};
use crate::ui::text_width::fit_to_width;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::ui::resolved_theme::ResolvedTheme;

/// Widths of the mask, open command, view command and terminal columns.
struct Columns {
    mask: usize,
    open: usize,
    view: usize,
    terminal: usize,
}

impl Columns {
    /// The terminal column as wide as its title, then the rest split
    /// 46/26/rest after the separators.
    fn for_width(width: usize) -> Self {
        let terminal = crate::ui::text_width::display_width(&t("col_terminal"));
        let available_width = width.saturating_sub(11 + terminal);
        let mask = available_width * 46 / 100;
        let open = available_width * 26 / 100;
        let view = available_width.saturating_sub(mask).saturating_sub(open);
        Self {
            mask,
            open,
            view,
            terminal,
        }
    }

    fn row(&self, mask: &str, open: &str, view: &str, terminal: &str) -> String {
        format!(
            " {} | {} | {} | {} ",
            fit_to_width(mask, self.mask),
            fit_to_width(open, self.open),
            fit_to_width(view, self.view),
            fit_to_width(terminal, self.terminal),
        )
    }
}

impl DialogView for FileAssociationsDialog {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size) = (cx.theme, cx.area);
        let FileAssociationsDialog {
            rules,
            cursor_idx,
            editing_idx,
            editing_field,
            edit_buffer,
            original_rule: _,
        } = self;
        let area = centered_rect_in(75, 60, size);
        f.render_widget(Clear, area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.ui.accent))
            .title(t("prompt_associations_title"))
            .style(Style::default().bg(theme.popup_bg));

        let inner = block.inner(area);
        f.render_widget(block, area);

        let editing = editing_idx.is_some();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(if editing {
                vec![
                    Constraint::Min(0),
                    Constraint::Length(3),
                    Constraint::Length(2),
                ]
            } else {
                vec![Constraint::Min(0), Constraint::Length(2)]
            })
            .split(inner);

        // 1. Renderizar Listado de Reglas
        let list_paragraph = Paragraph::new(rule_lines(rules, *cursor_idx, chunks[0], theme))
            .style(Style::default().fg(theme.popup_fg));
        f.render_widget(list_paragraph, chunks[0]);
        if !editing {
            // Rules under the header row, scrolled as `rule_lines` scrolls them.
            let rows = Rect {
                y: chunks[0].y + 1,
                height: chunks[0].height.saturating_sub(1),
                ..chunks[0]
            };
            let start = cursor_idx.saturating_sub(rows.height as usize / 2);
            crate::ui::popup::kit::mouse::list_rows(rows, start, rules.len(), *cursor_idx);
        }

        // 2. Renderizar Cuadro de Edición
        if editing {
            render_edit_box(f, chunks[1], *editing_field, edit_buffer, theme);
        }

        // 3. Renderizar Leyenda/Hint de Teclas al pie
        let hint_text = if editing {
            format!(
                "{}  {}",
                t("associations_hint_edit"),
                t("associations_no_shell")
            )
        } else if rules.is_empty() {
            t("associations_hint_nav_empty")
        } else {
            t("associations_hint_nav")
        };
        let hint_paragraph =
            Paragraph::new(Span::styled(hint_text, Style::default().fg(theme.ui.muted)))
                .wrap(ratatui::widgets::Wrap { trim: true });
        f.render_widget(hint_paragraph, chunks[if editing { 2 } else { 1 }]);
    }
}

/// Header and the rules visible around the cursor (or a "no rules" note).
fn rule_lines(
    rules: &[crate::config::associations::AssocRule],
    cursor_idx: usize,
    area: Rect,
    theme: &ResolvedTheme,
) -> Vec<Line<'static>> {
    let columns = Columns::for_width(area.width as usize);
    let mut list_lines = vec![Line::from(vec![Span::styled(
        columns.row(
            &t("col_mask"),
            &t("col_open_command"),
            &t("col_view_command"),
            &t("col_terminal"),
        ),
        Style::default().add_modifier(Modifier::UNDERLINED),
    )])];

    if rules.is_empty() {
        list_lines.push(Line::from(""));
        list_lines.push(Line::from(Span::styled(
            format!("   {}", t("associations_no_rules")),
            Style::default().fg(theme.popup_fg),
        )));
        return list_lines;
    }
    let list_height = area.height.saturating_sub(1) as usize;
    let scroll_start = cursor_idx.saturating_sub(list_height / 2);
    let same_as_open = t("associations_same_as_open");
    let terminal_yes = t("associations_terminal_yes");
    let cursor_style = theme.selection().add_modifier(Modifier::BOLD);
    let normal = Style::default().fg(theme.popup_fg);
    for (i, rule) in rules
        .iter()
        .enumerate()
        .skip(scroll_start)
        .take(list_height)
    {
        let view_cmd_str = rule.view_cmd.as_deref().unwrap_or(&same_as_open);
        let terminal = if rule.terminal {
            terminal_yes.as_str()
        } else {
            ""
        };
        let line_str = columns.row(&rule.mask, &rule.open_cmd, view_cmd_str, terminal);
        let style = if i == cursor_idx {
            cursor_style
        } else {
            normal
        };
        list_lines.push(Line::from(Span::styled(line_str, style)));
    }
    list_lines
}

/// Box editing one field of the rule under the cursor.
fn render_edit_box(
    f: &mut Frame,
    area: Rect,
    editing_field: usize,
    edit_buffer: &crate::app::text_input::TextField,
    theme: &ResolvedTheme,
) {
    let field_label = match editing_field {
        0 => t("associations_editing_mask"),
        1 => t("associations_editing_open"),
        2 => t("associations_editing_view"),
        _ => String::new(),
    };
    let style = theme.popup_fg();
    let label = format!(" {} ", field_label);
    let room = usize::from(area.width.saturating_sub(2))
        .saturating_sub(crate::ui::text_width::display_width(&label));
    let mut spans = vec![Span::styled(label, style)];
    let view = crate::ui::popup::kit::FieldView::new(edit_buffer, room);
    spans.extend(view.spans(style, theme.selection(), true));
    let edit_paragraph = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.ui.warning)),
    );
    f.render_widget(edit_paragraph, area);
}

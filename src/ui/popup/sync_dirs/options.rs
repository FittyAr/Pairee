//! Options form of the Synchronize folders dialog.

use crate::app::state::popup::SyncDialog;
use crate::app::state::popup::sync::{OPTIONS_FORM, rows};
use crate::config::localization::t;
use crate::fs::sync::SyncDirection;
use crate::ui::popup::kit::{self, FocusStyles};
use crate::ui::resolved_theme::ResolvedTheme;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::Paragraph,
};

/// Width of the options form: 72 columns, or wider when the longest
/// direction row (with its help) or title needs it, so changing the
/// direction never cuts it; never wider than the screen.
fn form_width(screen: Rect) -> u16 {
    use crate::ui::text_width::display_width;
    let widest = SyncDirection::ALL
        .iter()
        .flat_map(|direction| {
            let label = t(direction.label_key());
            let row = t("sync_direction_row").replacen("{}", &label, 1);
            // The focus marker before the row; the title between corners.
            [
                display_width(&row) + 2,
                display_width(&super::title(*direction)),
            ]
        })
        .max()
        .unwrap_or(0);
    u16::try_from(widest + 2)
        .unwrap_or(u16::MAX)
        .max(72)
        .min(screen.width)
}

/// A "Left:" / "Right:" row: `template` with `path` in its `{}`, the path
/// shortened from the left with `…` (as the panel titles do) so the row
/// fits in `width` columns; the end of a path tells folders apart.
fn path_row(template: &str, path: &std::path::Path, width: u16) -> String {
    use crate::ui::text_width::{display_width, shorten_left};
    let fixed = display_width(&template.replacen("{}", "", 1));
    let room = usize::from(width).saturating_sub(fixed);
    template.replacen("{}", &shorten_left(&path.display().to_string(), room), 1)
}

pub(super) fn render(f: &mut Frame, dialog: &SyncDialog, theme: &ResolvedTheme, size: Rect) {
    let inner = kit::dialog_frame(
        f,
        size,
        (form_width(size), 12),
        super::title(dialog.options.direction),
        Style::default().fg(theme.ui.warning),
        theme,
    );
    let mut constraints = vec![Constraint::Length(1); 6];
    constraints.extend([
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Length(1),
    ]);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);
    let styles = FocusStyles::from_theme(theme);
    let fg = theme.popup_fg();
    let path_line = |key: &str, path: &std::path::Path| {
        Paragraph::new(path_row(&t(key), path, inner.width)).style(fg)
    };
    f.render_widget(path_line("sync_left_path", &dialog.left), chunks[0]);
    f.render_widget(path_line("sync_right_path", &dialog.right), chunks[1]);
    f.render_widget(kit::separator(inner.width, fg), chunks[2]);

    let focus = kit::mouse::FormFocus::new(OPTIONS_FORM, dialog.focus);
    let direction =
        t("sync_direction_row").replacen("{}", &t(dialog.options.direction.label_key()), 1);
    let content = t("sync_compare_content").replacen("{}", dialog.algorithm.as_str(), 1);
    let option_rows = [
        (rows::DIRECTION, direction),
        (
            rows::CONTENT,
            kit::checkbox_row(dialog.options.content_hash.is_some(), &content),
        ),
        (
            rows::HIDDEN,
            kit::checkbox_row(dialog.options.ignore_hidden, &t("sync_ignore_hidden")),
        ),
    ];
    for (row, text) in option_rows {
        kit::form_option(f, chunks[3 + row], &text, row, focus, styles);
    }
    kit::form_labelled_field(
        f,
        chunks[6],
        (&t("sync_mask"), &dialog.mask),
        rows::MASK,
        focus,
        styles,
    );
    f.render_widget(kit::separator(inner.width, fg), chunks[7]);
    let buttons = [t("sync_btn_compare"), t("btn_cancel_bracket")];
    kit::form_buttons(f, chunks[8], &buttons, focus, styles);
}

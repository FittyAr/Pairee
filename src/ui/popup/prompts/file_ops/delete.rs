use crate::app::state::popup::ConfirmDelete;
use crate::config::localization::t;
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::Paragraph,
};

impl DialogView for ConfirmDelete {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size) = (cx.theme, cx.area);
        let ConfirmDelete {
            paths,
            cursor_idx,
            to_trash,
            folders,
        } = self;
        let title = t(if *to_trash {
            "prompt_trash_title"
        } else {
            "prompt_delete_title"
        });
        let inner = crate::ui::popup::kit::dialog_frame(
            f,
            size,
            (50, 8),
            title,
            crate::ui::popup::kit::fg(theme.ui.danger),
            theme,
        );

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Length(2)])
            .split(inner);

        let folders_count = *folders;
        let files_count = paths.len().saturating_sub(folders_count);

        let part_files = if files_count > 0 {
            Some(t("delete_confirm_files").replacen("{}", &files_count.to_string(), 1))
        } else {
            None
        };

        let part_folders = if folders_count > 0 {
            Some(t("delete_confirm_folders").replacen("{}", &folders_count.to_string(), 1))
        } else {
            None
        };

        let target_desc = match (part_files, part_folders) {
            (Some(f), Some(d)) => format!("{}{}{}", f, t("delete_confirm_conjunction"), d),
            (Some(f), None) => f,
            (None, Some(d)) => d,
            (None, None) => "0 items".to_string(),
        };

        // A permanent deletion says so: the title alone was easy to miss.
        let message = if *to_trash {
            "delete_confirm_msg_trash"
        } else {
            "delete_confirm_msg"
        };
        let text = t(message).replacen("{}", &target_desc, 1);

        f.render_widget(
            Paragraph::new(text)
                .alignment(ratatui::layout::Alignment::Center)
                .wrap(ratatui::widgets::Wrap { trim: true })
                .style(Style::default().fg(theme.popup_fg)),
            chunks[0],
        );

        render_buttons(f, chunks[1], *cursor_idx, theme);
    }
}

/// `[Delete]  [Cancel]`, the focused one highlighted; Left + Enter deletes,
/// Esc cancels.
fn render_buttons(
    f: &mut Frame,
    area: Rect,
    cursor_idx: usize,
    theme: &crate::ui::resolved_theme::ResolvedTheme,
) {
    let labels = [t("btn_delete_bracket"), t("btn_cancel_bracket")];
    let styles = crate::ui::popup::kit::FocusStyles::from_theme(theme);
    {
        use crate::ui::popup::kit::mouse::{key, span_buttons};
        use crossterm::event::{KeyCode, KeyEvent};
        // Left focuses [Delete], Enter runs the focused button.
        let delete = vec![
            KeyEvent::from(KeyCode::Left),
            KeyEvent::from(KeyCode::Enter),
        ];
        span_buttons(area, &labels, (2, true), vec![delete, key(KeyCode::Esc)]);
    }
    f.render_widget(
        crate::ui::popup::kit::button_bar(&labels, Some(cursor_idx), styles),
        area,
    );
}

#[cfg(test)]
mod tests {
    use crate::config::localization::t;
    use crate::test_harness::Harness;

    #[test]
    fn folders_are_counted_once_from_the_listing() {
        let mut h = Harness::new();
        h.mkdir("work/left/sub");
        h.reread().focus("sub").keys("@delete");
        let folders = t("delete_confirm_folders").replacen("{}", "1", 1);
        let shown: String = folders.chars().take(11).collect();
        h.assert_screen(&shown);
        // Redrawing does not look at the disk again.
        std::fs::remove_dir(h.left().join("sub")).unwrap();
        h.render();
        h.assert_screen(&shown);
    }

    #[test]
    fn a_permanent_deletion_says_so_and_trash_does_not() {
        let mut h = Harness::new();
        h.write("work/left/a.txt", "x");
        h.reread().focus("a.txt").keys("@delete");
        h.assert_screen("Permanently delete 1 file(s)?");
        h.assert_screen("This cannot be undone.");
        h.keys("Esc");
        h.ctx.config.settings.delete_to_recycle_bin = true;
        h.keys("@delete");
        h.assert_screen("Move 1 file(s) to the trash?");
        h.assert_no_screen("Permanently");
    }
}

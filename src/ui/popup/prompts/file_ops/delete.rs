use crate::app::state::popup::ConfirmDelete;
use crate::config::localization::t;
use crate::ui::popup::view::{DialogView, ViewCtx};
use crate::ui::wrap::wrap_text;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::Line,
    widgets::Paragraph,
};

/// Width of the delete confirmation, borders included.
const WIDTH: u16 = 50;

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
        let target_desc = target_text(paths, *folders);

        // A permanent deletion says so: the title alone was easy to miss.
        let message = if *to_trash {
            "delete_confirm_msg_trash"
        } else {
            "delete_confirm_msg"
        };
        let text = t(message).replacen("{}", &target_desc, 1);
        // Wrapped beforehand, so the dialog grows with a long message (a
        // folder's "and all their contents") and keeps the blank line
        // above the buttons.
        let lines: Vec<Line<'static>> = wrap_text(&text, usize::from(WIDTH - 2))
            .into_iter()
            .map(|line| Line::raw(line.trim().to_string()))
            .collect();
        let message_rows = u16::try_from(lines.len() + 1).unwrap_or(u16::MAX);

        let inner = crate::ui::popup::kit::dialog_frame(
            f,
            size,
            (WIDTH, message_rows + 4),
            title,
            crate::ui::popup::kit::fg(theme.ui.danger),
            theme,
        );
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(message_rows), Constraint::Length(2)])
            .split(inner);

        f.render_widget(
            Paragraph::new(lines)
                .alignment(ratatui::layout::Alignment::Center)
                .style(Style::default().fg(theme.popup_fg)),
            chunks[0],
        );

        render_buttons(f, chunks[1], *cursor_idx, theme);
    }
}

/// What the question names: one item by its name, several by how many
/// files and folders there are.
fn target_text(paths: &[std::path::PathBuf], folders: usize) -> String {
    if let [path] = paths {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let key = if folders == 1 {
            "delete_confirm_one_folder"
        } else {
            "delete_confirm_one_file"
        };
        return t(key).replacen("{}", &name, 1);
    }
    let files = paths.len().saturating_sub(folders);
    let count = |key: &str, n: usize| (n > 0).then(|| t(key).replacen("{}", &n.to_string(), 1));
    match (
        count("delete_confirm_files", files),
        count("delete_confirm_folders", folders),
    ) {
        (Some(f), Some(d)) => format!("{}{}{}", f, t("delete_confirm_conjunction"), d),
        (Some(f), None) => f,
        (None, Some(d)) => d,
        (None, None) => String::new(),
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
        let folders = t("delete_confirm_one_folder").replacen("{}", "sub", 1);
        let shown: String = folders.chars().take(11).collect();
        h.assert_screen(&shown);
        // Redrawing does not look at the disk again.
        std::fs::remove_dir(h.left().join("sub")).unwrap();
        h.render();
        h.assert_screen(&shown);
    }

    #[test]
    fn a_folder_deletion_keeps_the_blank_line_above_the_buttons() {
        let mut h = Harness::new();
        h.mkdir("work/left/sub");
        h.write("work/left/a.txt", "x");
        for name in ["sub", "a.txt"] {
            h.reread().focus(name).keys("@delete");
            let (_, last) = h.locate("This cannot be undone.");
            let (_, buttons) = h.locate(&t("btn_delete_bracket"));
            assert_eq!(buttons, last + 2, "{name}:\n{}", h.screen_text());
            h.keys("Esc");
        }
    }

    #[test]
    fn a_permanent_deletion_says_so_and_trash_does_not() {
        let mut h = Harness::new();
        h.write("work/left/a.txt", "x");
        h.reread().focus("a.txt").keys("@delete");
        h.assert_screen("Permanently delete the file \"a.txt\"?");
        h.assert_screen("This cannot be undone.");
        h.keys("Esc");
        h.ctx.config.settings.delete_to_recycle_bin = true;
        h.keys("@delete");
        h.assert_screen("Move the file \"a.txt\" to the trash?");
        h.assert_no_screen("Permanently");
    }

    #[test]
    fn several_items_are_counted() {
        let mut h = Harness::new();
        h.write("work/left/a.txt", "x");
        h.write("work/left/b.txt", "x");
        h.mkdir("work/left/sub");
        h.reread().focus("sub").keys("Insert*3 @delete");
        h.assert_screen("2 file(s) and 1 folder(s)");
    }
}

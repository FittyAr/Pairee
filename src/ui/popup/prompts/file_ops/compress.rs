//! The Compress dialog: what is packed and where, then the name, format,
//! level and password rows and the buttons.

use crate::app::input_popup::compress::{ROW_FORMAT, ROW_LEVEL, ROW_NAME, ROW_PASSWORD};
use crate::app::state::popup::CompressPrompt;
use crate::app::state::popup::forms::COMPRESS_FORM;
use crate::config::localization::t;
use crate::ui::popup::kit::{self, FocusStyles, mouse::FormFocus};
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    text::Line,
    widgets::Paragraph,
};

impl DialogView for CompressPrompt {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let theme = cx.theme;
        let inner = kit::dialog_frame(
            f,
            cx.area,
            (64, 13),
            t("prompt_compress_title"),
            kit::fg(theme.ui.warning),
            theme,
        );
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .split(inner);
        let scope = kit::items_label(
            &self.targets,
            "prompt_compress_sing",
            "prompt_compress_plur",
        );
        let dest = t("prompt_copy_dest").replacen("{}", &self.dest_dir.to_string_lossy(), 1);
        f.render_widget(
            Paragraph::new(vec![Line::from(scope), Line::from(dest)]).style(theme.popup_fg()),
            rows[0],
        );
        let styles = FocusStyles::from_theme(theme);
        let form = FormFocus::new(COMPRESS_FORM, self.cursor_idx);
        kit::form_inline_field(
            f,
            rows[1],
            (&t("compress_name"), &self.input),
            ROW_NAME,
            form,
            styles,
        );
        let format = t("compress_format").replace("{}", self.format.extension());
        kit::form_option(f, rows[2], &format, ROW_FORMAT, form, styles);
        let level = t("compress_level").replace("{}", &t(self.level.label_key()));
        kit::form_option(f, rows[3], &level, ROW_LEVEL, form, styles);
        // A tar format shows why it takes none, unless one was typed (it
        // stays visible so it can be cleared).
        if self.format.takes_password() || !self.password.text().is_empty() {
            let shown = kit::masked(&self.password);
            let label = t("compress_password");
            kit::form_inline_field(f, rows[4], (&label, &shown), ROW_PASSWORD, form, styles);
        } else {
            let note = t("compress_no_password");
            kit::form_option(f, rows[4], &note, ROW_PASSWORD, form, styles);
        }
        f.render_widget(
            Paragraph::new(t("compress_hint")).style(theme.popup_fg()),
            rows[6],
        );
        kit::form_buttons(
            f,
            rows[7],
            &[t("compress_start_bracket"), t("btn_cancel_bracket")],
            form,
            styles,
        );
    }
}

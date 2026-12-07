use crate::app::state::popup::ExtractPrompt;
use crate::config::localization::t;
use crate::ui::popup::kit;
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::Frame;

impl DialogView for ExtractPrompt {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size) = (cx.theme, cx.area);
        let label = kit::items_label(&self.archives, "prompt_extract_sing", "prompt_extract_plur");
        let note = if self.other_panel_not_local {
            format!("\n {}\n", t("extract_other_panel_not_local"))
        } else {
            String::new()
        };
        let template = format!(
            "\n {label}\n > {{}}\n{note}\n {}",
            t("prompt_confirm_cancel_hint")
        );
        let height = if self.other_panel_not_local { 9 } else { 7 };
        kit::PromptBox {
            size: (60, height),
            title: t("prompt_extract_title"),
            border: kit::fg(theme.ui.warning),
            template: &template,
            field: &self.input,
        }
        .render(f, size, theme);
    }
}

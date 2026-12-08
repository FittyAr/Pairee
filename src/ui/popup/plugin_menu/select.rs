use crate::app::state::popup::SelectDevPlugin;
use crate::config::localization::t;
use crate::ui::popup::kit::{ListPopup, Scroll, list_area};
use crate::ui::popup::view::{DialogView, ViewCtx};
use crate::ui::scrollbar::ScrollTargetId;
use ratatui::Frame;

impl DialogView for SelectDevPlugin {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size, scrollbar) = (cx.theme, cx.area, cx.scrollbar());
        let SelectDevPlugin {
            options,
            cursor_idx,
            ..
        } = self;
        let width = options
            .iter()
            .map(|(name, _)| crate::ui::text_width::display_width(name))
            .max()
            .unwrap_or(0);
        let title = t("dev_plugin_select_title");
        ListPopup {
            // Two extra columns for the scrollbar.
            area: list_area(size, &title, width.max(30) + 2, options.len(), 15),
            title,
            border: theme.ui.warning,
            empty: None,
            header: Vec::new(),
            rows: options
                .iter()
                .map(|(name, _)| (name.clone(), theme.popup_fg()))
                .collect(),
            cursor: *cursor_idx,
            scroll: Scroll::Centered,
            hint: None,
            scrollbar: Some((scrollbar, ScrollTargetId::PluginSelect)),
        }
        .render(f, theme);
    }
}

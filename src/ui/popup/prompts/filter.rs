//! One-field prompts: panel filter, quick filter, copy/move filter, the tab
//! title and the in-panel search.

use crate::app::input::panel_find::NameMatch;
use crate::app::state::popup::{
    CopyMoveFilterPrompt, FilePanelFilterPrompt, PanelSearch, QuickFilterPrompt, RenameTabPrompt,
};
use crate::app::text_input::TextField;
use crate::config::localization::t;
use crate::ui::popup::kit;
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::Frame;

/// Height of a one-field prompt: a blank row, the text, a blank row, the
/// field, a blank row and the hint, inside the border.
const PROMPT_HEIGHT: u16 = 9;
/// Height of the in-panel search box: the field row inside the border.
const SEARCH_HEIGHT: u16 = 3;
/// Width the prompts start from (wider when their text needs it).
const PROMPT_WIDTH: u16 = 50;

/// A one-field prompt: `keys` are the title and text translation keys.
fn one_field(f: &mut Frame, cx: &ViewCtx<'_>, input: &TextField, keys: (&str, &str)) {
    field_box(f, cx, input, keys, PROMPT_HEIGHT);
}

fn field_box(
    f: &mut Frame,
    cx: &ViewCtx<'_>,
    input: &TextField,
    (title, text): (&str, &str),
    height: u16,
) {
    kit::PromptBox {
        size: (PROMPT_WIDTH, height),
        title: t(title),
        border: kit::fg(cx.theme.ui.accent),
        template: &t(text),
        field: input,
    }
    .render(f, cx.area, cx.theme);
}

impl DialogView for PanelSearch {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let keys = match self.how {
            NameMatch::Substring => ("prompt_panel_search_title", "prompt_panel_search_text"),
            NameMatch::Prefix => ("prompt_quick_search_title", "prompt_quick_search_text"),
        };
        // One row, as Far's quick search: the list stays in view.
        field_box(f, cx, &self.query, keys, SEARCH_HEIGHT);
    }
}

impl DialogView for FilePanelFilterPrompt {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let keys = ("prompt_filter_title", "prompt_filter_text");
        one_field(f, cx, &self.input, keys);
    }
}

impl DialogView for CopyMoveFilterPrompt {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let keys = ("prompt_filter_title", "prompt_filter_text");
        one_field(f, cx, &self.input, keys);
    }
}

impl DialogView for QuickFilterPrompt {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let keys = ("prompt_quick_filter_title", "prompt_quick_filter_text");
        one_field(f, cx, &self.input, keys);
    }
}

impl DialogView for RenameTabPrompt {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let keys = ("prompt_rename_tab_title", "prompt_rename_tab_text");
        one_field(f, cx, &self.input, keys);
    }
}

//! The command line: a prompt (screen and clipboard indicators, the active
//! folder) and the typed text with its cursor, scrolled sideways so what is
//! being typed stays visible however long the prompt or the text are.

use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::app::state::file_clipboard::ClipMode;
use crate::config::localization::t;
use crate::ui::popup::kit::FieldView;
use crate::ui::text_width::{display_width, shorten_left};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

/// The prompt never takes more than this share (1/N) of the line while the
/// line is in use, so the text always has room.
const PROMPT_SHARE: usize = 2;

pub fn render_cli(f: &mut Frame, area: Rect, state: &AppState, context: &AppContext) {
    let theme = &context.theme();
    let width = usize::from(area.width);
    let prompt = prompt(state);
    let editing = state.cli.is_active();
    let prompt = if editing {
        shorten_left(&prompt, (width / PROMPT_SHARE).max(1))
    } else {
        prompt
    };
    let text_style = Style::default().fg(theme.cli_fg);
    let room = width.saturating_sub(display_width(&prompt));
    let mut spans = vec![Span::styled(prompt, Style::default().fg(theme.header_fg))];
    spans.extend(FieldView::new(&state.cli.field, room).spans(
        text_style,
        text_style.add_modifier(Modifier::REVERSED),
        editing,
    ));
    let used: usize = spans.iter().map(|s| display_width(&s.content)).sum();
    if !editing && let Some(hint) = commands_hint(context) {
        // Right-aligned, only where it fits after the prompt.
        let room = width.saturating_sub(used);
        let hint_width = display_width(&hint);
        if room >= hint_width + 2 {
            spans.push(Span::raw(" ".repeat(room - hint_width)));
            spans.push(Span::styled(hint, Style::default().fg(theme.ui.muted)));
        }
    }
    let paragraph = Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.cli_bg));
    f.render_widget(paragraph, area);
    crate::ui::hit::register(
        area,
        crate::ui::hit::HitTarget::Action(crate::keybindings::Action::FocusCli),
    );
}

/// In presets whose letters are commands (Neovim, yazi) the idle command
/// line says how to reach it, the command palette and the key list, with
/// the keys of the keymap (`! command line · : palette · g ? keys`).
fn commands_hint(context: &AppContext) -> Option<String> {
    use crate::keybindings::Action;
    use crate::keybindings::options::TypingMode;
    let resolver = &context.resolver;
    if resolver.options().typing != TypingMode::Commands {
        return None;
    }
    let key = |action| resolver.key_for_action(action);
    let cli = key(Action::FocusCli)?;
    let palette = key(Action::CommandPalette)?;
    let keys = key(Action::WhichKey)?;
    Some(
        t("cli_commands_hint")
            .replace("{cli}", cli)
            .replace("{palette}", palette)
            .replace("{keys}", keys),
    )
}

/// Screens and clipboard indicators, the active folder and the shell sign.
fn prompt(state: &AppState) -> String {
    let prompt_symbol = if cfg!(target_os = "windows") {
        ">"
    } else {
        "$ "
    };
    let screen_indicator = if state.screens.len() > 1 {
        t("cli_screens_indicator")
            .replacen("{}", &(state.screens.active_index() + 1).to_string(), 1)
            .replacen("{}", &state.screens.len().to_string(), 1)
    } else {
        String::new()
    };
    let clipboard_indicator = state
        .file_clipboard
        .as_ref()
        .map(|clip| {
            let key = match clip.mode {
                ClipMode::Copy => "clipboard_indicator_copy",
                ClipMode::Cut => "clipboard_indicator_cut",
            };
            format!("{} ", t(key).replace("{}", &clip.paths.len().to_string()))
        })
        .unwrap_or_default();
    format!(
        "{screen_indicator}{clipboard_indicator}{}{prompt_symbol}",
        state.get_active_panel().path_text()
    )
}

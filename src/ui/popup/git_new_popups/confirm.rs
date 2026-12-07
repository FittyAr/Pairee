use crate::ui::popup::centered_rect_fixed;
use crate::ui::popup::kit;
use crate::ui::resolved_theme::ResolvedTheme;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

/// Space between the Yes and No buttons.
const BUTTON_GAP: &str = "    ";

/// Width, height and message lines of the confirmation on `screen`: half
/// the screen wide (wider if the buttons need it) and as tall as the
/// wrapped message, never less than a fifth of the screen.
fn dialog_layout(message: &str, buttons_width: usize, screen: Rect) -> (u16, u16, Vec<String>) {
    let buttons_width = u16::try_from(buttons_width).unwrap_or(u16::MAX);
    let width = (screen.width / 2)
        .max(buttons_width.saturating_add(2))
        .min(screen.width);
    let lines: Vec<String> =
        crate::ui::wrap::wrap_text(message, usize::from(width.saturating_sub(2)))
            .into_iter()
            .map(|line| line.trim_end().to_string())
            .collect();
    // Borders, spacer and buttons around the message.
    let needed = u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .saturating_add(4);
    let height = needed.max(screen.height / 5).min(screen.height);
    (width, height, lines)
}

/// Renders a generic confirm action popup.
pub fn render_confirm_action(
    f: &mut Frame,
    state: &crate::app::state::popup::GitConfirmActionState,
    theme: &ResolvedTheme,
    size: Rect,
) {
    let yes_text = format!(
        " [ {} (Enter) ] ",
        crate::config::localization::t("git_btn_yes")
    );
    let no_text = format!(
        " [ {} (Esc) ] ",
        crate::config::localization::t("git_btn_no")
    );
    let buttons_width = crate::ui::text_width::display_width(&yes_text)
        + BUTTON_GAP.len()
        + crate::ui::text_width::display_width(&no_text);
    let (width, height, lines) = dialog_layout(&state.message, buttons_width, size);
    let title = crate::config::localization::t("git_confirm_action_title");
    let inner = kit::frame_in(
        f,
        centered_rect_fixed(width, height, size),
        kit::accent_title(title, theme.ui.accent),
        kit::fg(theme.ui.accent),
        theme,
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),    // Message
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // Buttons: Yes / No
        ])
        .split(inner);

    // The message is wrapped here: a long warning must never be cut.
    let message: Vec<Line> = lines.into_iter().map(Line::from).collect();
    let msg_para = Paragraph::new(message)
        .alignment(ratatui::layout::Alignment::Center)
        .style(Style::default().fg(theme.popup_fg));
    f.render_widget(msg_para, chunks[0]);

    // Yes/No Buttons. By default YES is focused (we handle Enter / Esc).
    let yes_style = theme.selection().add_modifier(Modifier::BOLD);
    let no_style = Style::default().fg(theme.popup_fg);
    {
        use crate::ui::popup::kit::mouse::{key, span_buttons};
        use crossterm::event::KeyCode;
        let labels = [yes_text.clone(), no_text.clone()];
        span_buttons(
            chunks[2],
            &labels,
            (4, true),
            vec![key(KeyCode::Enter), key(KeyCode::Esc)],
        );
    }
    let buttons_line = Line::from(vec![
        Span::styled(yes_text, yes_style),
        Span::raw(BUTTON_GAP),
        Span::styled(no_text, no_style),
    ]);
    let buttons_para = Paragraph::new(buttons_line).alignment(ratatui::layout::Alignment::Center);
    f.render_widget(buttons_para, chunks[2]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::popup::GitConfirmActionState;
    use crate::app::state::types::GitConfirmedAction;
    use crate::config::localization::t;
    use crate::test_harness::Harness;

    #[test]
    fn a_long_message_is_wrapped_and_the_dialog_grows() {
        let message = "word ".repeat(60);
        let screen = Rect::new(0, 0, 100, 30);
        let (width, height, lines) = dialog_layout(message.trim(), 30, screen);
        assert_eq!(width, 50);
        assert!(lines.iter().all(|l| l.chars().count() <= 48));
        assert_eq!(lines.join(" "), message.trim());
        assert_eq!(usize::from(height), lines.len() + 4);
    }

    #[test]
    fn the_whole_warning_of_a_git_confirmation_is_shown() {
        let mut h = Harness::builder().size(150, 44).build();
        let message = t("git_confirm_abort_merge");
        h.state.dialogs.push(GitConfirmActionState {
            message: message.clone(),
            repo_path: h.root().to_path_buf(),
            action: GitConfirmedAction::AbortMerge,
        });
        h.render();
        let screen: String = h
            .screen_text()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let words: Vec<&str> = message.split_whitespace().collect();
        // The last words of the warning are on screen, on whatever line.
        h.assert_screen(words.last().expect("message"));
        assert!(
            words.iter().all(|w| screen.contains(w)),
            "missing words of {message:?} in:\n{}",
            h.screen_text()
        );
    }
}

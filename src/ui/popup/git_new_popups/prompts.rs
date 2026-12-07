//! Git name prompt (branch create / rename, stash save, tag create) and the
//! two-field dialogs (clone, add remote).

use crate::app::form::FieldPair;
use crate::app::state::popup::{GitNameAction, GitNamePromptState as Prompt};
use crate::config::localization::t;
use crate::ui::popup::centered_rect_in;
use crate::ui::popup::kit::{self, FocusStyles};
use crate::ui::resolved_theme::ResolvedTheme;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Modifier,
    widgets::Paragraph,
};

/// Title and label of a name prompt.
fn texts(action: &GitNameAction) -> (String, String) {
    match action {
        GitNameAction::CreateBranch { .. } => {
            (t("git_branch_create_title"), t("git_branch_create_prompt"))
        }
        GitNameAction::RenameBranch { old_name } => (
            t("git_branch_rename_title"),
            t("git_branch_rename_prompt").replace("{}", old_name),
        ),
        GitNameAction::SaveStash { include_untracked } => (
            t("git_stash_save_title"),
            format!(
                "{}  {} {}",
                t("git_stash_save_prompt"),
                if *include_untracked { "[X]" } else { "[ ]" },
                t("git_stash_untracked_hint")
            ),
        ),
        GitNameAction::CreateTag { target } => (
            t("git_tag_create_title"),
            t("git_tag_create_prompt").replacen("{}", short_target(target), 1),
        ),
    }
}

/// How a tag target is named in the prompt: a full commit hash is cut to the
/// 7 characters the Log shows; a ref such as `HEAD` stays as it is.
fn short_target(target: &str) -> &str {
    let is_full_hash = target.len() == 40 && target.bytes().all(|b| b.is_ascii_hexdigit());
    if is_full_hash { &target[..7] } else { target }
}

pub fn render_name_prompt(f: &mut Frame, prompt: &Prompt, theme: &ResolvedTheme, size: Rect) {
    let (title, label) = texts(&prompt.action);
    let inner = kit::frame_in(
        f,
        centered_rect_in(60, 25, size),
        kit::accent_title(format!(" {} ", title), theme.ui.accent),
        kit::fg(theme.ui.accent),
        theme,
    );
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // Prompt text
            Constraint::Length(3), // Input box
            Constraint::Length(1), // Spacing
            Constraint::Length(1), // Buttons
        ])
        .split(inner);

    f.render_widget(Paragraph::new(label), chunks[0]);
    let focus = kit::mouse::FormFocus::new(Prompt::FORM, prompt.cursor_idx);
    let field = kit::input_box(f, chunks[1], &prompt.input, prompt.cursor_idx == 0, theme);
    focus.field(chunks[1], 0, field);
    let styles = FocusStyles {
        active: theme.selection().add_modifier(Modifier::BOLD),
        normal: theme.popup_fg(),
    };
    let buttons = [
        format!(" [ {} ] ", t("btn_ok").trim()),
        format!(" [ {} ] ", t("btn_cancel").trim()),
    ];
    kit::form_buttons(f, chunks[3], &buttons, focus, styles);
}

/// Labels and hint of a two-field dialog.
pub struct PairTexts {
    pub title: String,
    pub labels: [String; 2],
    pub hint: String,
}

/// Clone / add-remote: two labelled input boxes and a hint line.
pub fn render_field_pair(
    f: &mut Frame,
    pair: &FieldPair,
    texts: PairTexts,
    theme: &ResolvedTheme,
    size: Rect,
) {
    let inner = kit::frame_in(
        f,
        centered_rect_in(65, 38, size),
        kit::accent_title(texts.title, theme.ui.accent),
        kit::fg(theme.ui.accent),
        theme,
    );
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // first label
            Constraint::Length(3), // first input box
            Constraint::Length(1), // second label
            Constraint::Length(3), // second input box
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // Hint bar
        ])
        .split(inner);
    for (i, label) in texts.labels.into_iter().enumerate() {
        f.render_widget(Paragraph::new(label).style(theme.popup_fg()), chunks[i * 2]);
        let area = chunks[i * 2 + 1];
        let field = kit::input_box(f, area, &pair.fields[i], pair.focus == i, theme);
        // The pair switches fields with Tab like a two-row form.
        kit::mouse::FormFocus::new(crate::app::form::FormLayout::new(2, 2), pair.focus)
            .field(area, i, field);
    }
    f.render_widget(kit::hint(texts.hint, theme), chunks[5]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::localization::translator::with_test_language;

    #[test]
    fn the_tag_prompt_names_the_commit() {
        let action = GitNameAction::CreateTag {
            target: "81797c4d0e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b".to_string(),
        };
        let (_, label) = with_test_language("en", || texts(&action));
        assert_eq!(label, "Enter tag name for commit '81797c4':");
    }

    #[test]
    fn the_tag_prompt_keeps_a_ref_name() {
        let action = GitNameAction::CreateTag {
            target: "HEAD".to_string(),
        };
        let (_, label) = with_test_language("es", || texts(&action));
        assert_eq!(label, "Nombre de la etiqueta para el commit 'HEAD':");
    }
}

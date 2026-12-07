//! The credential prompt of a background job: what is asked for, a masked
//! field and the keys that answer.

use crate::app::state::popup::CredentialPrompt;
use crate::config::localization::t;
use crate::credential_prompt::SecretKind;
use crate::ui::popup::kit::{self, TextBox};
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::Frame;

impl DialogView for CredentialPrompt {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let question = match self.kind {
            SecretKind::Password => "credential_prompt_password",
            SecretKind::Passphrase => "credential_prompt_passphrase",
            SecretKind::Certificate => return render_certificate(self, f, cx),
            SecretKind::HostKey => return render_host_key(self, f, cx),
        };
        let template = secret_template(
            self.retry,
            &t(question).replacen("{}", &self.subject, 1),
            usize::from(cx.area.width),
        );
        // As tall as its lines, so nothing is cut and no blank rows let
        // the dialog underneath show through.
        let rows = u16::try_from(template.lines().count() + 2).unwrap_or(u16::MAX);
        let shown = kit::masked(&self.input);
        kit::PromptBox {
            size: (SECRET_WIDTH.min(cx.area.width), rows),
            title: t("credential_prompt_title"),
            border: kit::fg(cx.theme.ui.warning),
            template: &template,
            field: &shown,
        }
        .render(f, cx.area, cx.theme);
    }
}

/// Narrowest box of the password / passphrase prompt.
const SECRET_WIDTH: u16 = 64;
/// Widest it grows for a long question (a deep key path...), within the
/// screen; longer lines wrap.
const SECRET_MAX_WIDTH: usize = 100;

/// The text of the password / passphrase prompt with `{}` where the field
/// goes: the retry note, the question, the field and the key hint, each
/// wrapped to fit a box no wider than [`SECRET_MAX_WIDTH`] or the screen
/// (`screen_width` columns).
fn secret_template(retry: bool, question: &str, screen_width: usize) -> String {
    // Borders and a blank column before the right one.
    let room = screen_width.min(SECRET_MAX_WIDTH).saturating_sub(3);
    let wrap = |text: &str| crate::ui::wrap::wrap_text(text, room).join("\n");
    let retry = if retry {
        format!("{}\n", wrap(&t("credential_prompt_retry")))
    } else {
        String::new()
    };
    // The subject is already in the question: the `{}` left is the field.
    format!(
        "{retry}{}\n{{}}\n\n{}",
        wrap(question),
        wrap(&t("credential_prompt_hint"))
    )
}

/// The unknown host key question: server, key type, SHA256 fingerprint, a
/// warning and the buttons (Reject focused first).
fn render_host_key(prompt: &CredentialPrompt, f: &mut Frame, cx: &ViewCtx<'_>) {
    use crate::app::state::popup::HostKeyButton;
    use crate::credential_prompt::CredentialRequest;
    use crate::ui::popup::kit::mouse::span_buttons;
    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::layout::{Constraint, Layout};
    use ratatui::widgets::{Paragraph, Wrap};

    let theme = cx.theme;
    let (server, key_type, fingerprint) = CredentialRequest::host_key_parts(&prompt.subject);
    let inner = kit::dialog_frame(
        f,
        cx.area,
        (78, 15),
        t("credential_prompt_host_key_title"),
        kit::fg(theme.ui.warning),
        theme,
    );
    let [body, _, buttons, hint] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    let (type_label, print_label) = (
        t("credential_prompt_host_key_type"),
        t("credential_prompt_host_key_fingerprint"),
    );
    let width = type_label.chars().count().max(print_label.chars().count()) + 1;
    let text = format!(
        "{}\n\n{type_label:<width$}{key_type}\n{print_label:<width$}{fingerprint}\n\n{}",
        t("credential_prompt_host_key").replacen("{}", server, 1),
        t("credential_prompt_host_key_warning"),
    );
    f.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .style(theme.popup_fg()),
        body,
    );
    let labels = [
        t("credential_prompt_host_key_once"),
        t("credential_prompt_host_key_save"),
        t("credential_prompt_host_key_reject"),
    ];
    // A click focuses its button from the left end and presses it.
    let press = |button: HostKeyButton| {
        let mut keys = vec![KeyEvent::from(KeyCode::Left); HostKeyButton::ALL.len()];
        keys.extend(vec![KeyEvent::from(KeyCode::Right); button.index()]);
        keys.push(KeyEvent::from(KeyCode::Enter));
        keys
    };
    span_buttons(
        buttons,
        &labels,
        (2, true),
        HostKeyButton::ALL.into_iter().map(press).collect(),
    );
    f.render_widget(
        kit::button_bar(
            &labels,
            Some(prompt.button.index()),
            kit::FocusStyles::from_theme(theme),
        ),
        buttons,
    );
    f.render_widget(kit::hint(t("credential_prompt_host_key_hint"), theme), hint);
}

/// The certificate question: server, fingerprint and the keys (no field).
fn render_certificate(prompt: &CredentialPrompt, f: &mut Frame, cx: &ViewCtx<'_>) {
    let (server, fingerprint) = prompt
        .subject
        .split_once('\n')
        .unwrap_or((prompt.subject.as_str(), ""));
    let body = format!(
        "{}\n\nSHA-256:\n{fingerprint}\n\n{}",
        t("credential_prompt_certificate").replacen("{}", server, 1),
        t("credential_prompt_certificate_hint")
    );
    TextBox {
        size: (72, 11),
        title: t("credential_prompt_certificate_title"),
        border: kit::fg(cx.theme.ui.danger),
        body: ratatui::text::Text::from(body),
        body_style: cx.theme.popup_fg(),
    }
    .render(f, cx.area, cx.theme);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_question_wraps_within_the_screen() {
        let question = format!("Passphrase of the key /{}:", "k".repeat(150));
        let template = secret_template(true, &question, 80);
        let widest = template
            .lines()
            .map(crate::ui::text_width::display_width)
            .max()
            .unwrap_or(0);
        assert!(widest <= 77, "{template}");
        assert_eq!(template.matches("{}").count(), 1, "one field");
        let short = secret_template(false, "Password for me@host:", 200);
        assert_eq!(short.lines().count(), 4, "{short}");
    }
}

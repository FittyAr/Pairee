//! The one-time question about opt-in diagnostics.

use crate::app::state::popup::TelemetryConsent;
use crate::config::localization::t;
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Text},
    widgets::{Paragraph, Wrap},
};

/// Title and description keys of each choice, in [`TelemetryConsent::CHOICES`] order.
pub const CHOICE_KEYS: [(&str, &str); 3] = [
    ("telemetry_choice_all", "telemetry_choice_all_desc"),
    ("telemetry_choice_errors", "telemetry_choice_errors_desc"),
    ("telemetry_choice_none", "telemetry_choice_none_desc"),
];

impl DialogView for TelemetryConsent {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let theme = cx.theme;
        let cursor_idx = self.cursor_idx;
        let inner = crate::ui::popup::kit::dialog_frame(
            f,
            cx.area,
            (76, 4 + 4 + 3 * CHOICE_KEYS.len() as u16 + 4 + 1),
            t("telemetry_title"),
            crate::ui::popup::kit::fg(theme.ui.accent),
            theme,
        );

        let constraints: Vec<Constraint> = std::iter::once(Constraint::Length(4))
            .chain(CHOICE_KEYS.iter().map(|_| Constraint::Length(3)))
            .chain([Constraint::Length(4), Constraint::Min(1)])
            .collect();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(constraints)
            .split(inner);

        f.render_widget(
            Paragraph::new(t("telemetry_intro"))
                .style(Style::default().fg(theme.popup_fg))
                .wrap(Wrap { trim: true }),
            chunks[0],
        );

        for (i, (title, desc)) in CHOICE_KEYS.iter().enumerate() {
            crate::ui::popup::kit::mouse::list_item(chunks[i + 1], (i, cursor_idx), &[]);
            let selected = i == cursor_idx;
            let style = if selected {
                theme.selection().add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.popup_fg)
            };
            let mark = if selected { ">" } else { " " };
            f.render_widget(
                Paragraph::new(Text::from(vec![
                    Line::from(format!(" {mark} {}", t(title))),
                    Line::from(format!("    {}", t(desc))),
                ]))
                .style(style)
                .wrap(Wrap { trim: false }),
                chunks[i + 1],
            );
        }

        let n = CHOICE_KEYS.len();
        f.render_widget(
            Paragraph::new(t("telemetry_never_sent"))
                .style(Style::default().fg(theme.ui.muted))
                .wrap(Wrap { trim: true }),
            chunks[n + 1],
        );
        f.render_widget(
            Paragraph::new(t("telemetry_hint")).style(Style::default().fg(theme.ui.muted)),
            chunks[n + 2],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_has_a_title_and_description() {
        use crate::config::localization::translator::get_default_english_translation as en;
        assert_eq!(CHOICE_KEYS.len(), TelemetryConsent::CHOICES.len());
        for (title, desc) in CHOICE_KEYS {
            for key in [title, desc] {
                assert_ne!(en(key), key);
            }
        }
        for key in [
            "telemetry_title",
            "telemetry_intro",
            "telemetry_never_sent",
            "telemetry_hint",
        ] {
            assert_ne!(en(key), key);
        }
    }

    #[test]
    fn the_dialog_draws_every_choice() {
        let mut h = crate::test_harness::Harness::builder()
            .size(100, 40)
            .build();
        h.state
            .dialogs
            .replace(crate::app::state::PopupType::TelemetryConsent(
                TelemetryConsent::new(),
            ));
        h.state.mark_ui_dirty();
        h.render();
        for (title, _) in CHOICE_KEYS {
            h.locate(&t(title));
        }
    }
}

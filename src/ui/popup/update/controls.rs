use crate::config::localization::t;
use crate::update::UpdateProgress;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

pub fn render_controls(
    f: &mut Frame,
    layout: &[Rect],
    cursor_idx: usize,
    install_progress: Option<&UpdateProgress>,
    error: Option<&String>,
    theme: &crate::ui::resolved_theme::ResolvedTheme,
) {
    let method = crate::update::detect::detect_install_method();
    let is_managed = method.is_managed();

    let first = if is_managed {
        "update_btn_copy"
    } else {
        "update_btn_now"
    };
    let buttons = [first, "update_btn_later", "update_btn_ignore"]
        .into_iter()
        .enumerate()
        .map(|(idx, key)| (t(key), idx))
        .collect::<Vec<_>>();

    let btn_constraints = vec![Constraint::Ratio(1, buttons.len() as u32); buttons.len()];
    let btn_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(btn_constraints)
        .split(layout[4]);

    for (i, (label, idx)) in buttons.iter().enumerate() {
        let is_selected = cursor_idx == *idx;
        let btn_style = if is_selected {
            Style::default()
                .fg(theme.ui.badge_fg)
                .bg(theme.ui.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.popup_fg).bg(theme.popup_bg)
        };
        let btn_text = if is_selected {
            format!("[ {} ]", label)
        } else {
            format!("  {}  ", label)
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(btn_text, btn_style)))
                .alignment(ratatui::layout::Alignment::Center),
            btn_cols[i],
        );
        // Right / Left walk the buttons, Enter presses the focused one.
        let mut keys = crate::ui::popup::kit::mouse::presses(
            *idx as i64 - cursor_idx as i64,
            crossterm::event::KeyCode::Right,
            crossterm::event::KeyCode::Left,
        );
        keys.push(crossterm::event::KeyEvent::from(
            crossterm::event::KeyCode::Enter,
        ));
        crate::ui::popup::kit::mouse::keys(btn_cols[i], keys);
    }

    // Progress bar (during download/install)
    if let Some(progress) = install_progress {
        let gauge_area = layout[5];
        if gauge_area.height > 0 {
            let gauge = Gauge::default()
                .block(Block::default().borders(Borders::NONE))
                .gauge_style(Style::default().fg(theme.ui.accent).bg(theme.ui.muted))
                .ratio(progress.ratio())
                .label(progress_label(progress));
            f.render_widget(gauge, gauge_area);
        }
    }

    // Error message
    if let Some(err) = error {
        let err_area = layout[6];
        if err_area.height > 0 {
            let short_err = crate::ui::text_width::truncate_to_width(
                err,
                (err_area.width as usize).saturating_sub(3),
            );
            f.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    format!(" ⚠ {}", short_err),
                    Style::default().fg(theme.ui.danger),
                ))),
                err_area,
            );
        }
    }
}

/// "Downloading... 42% (12.3 of 29.0 MB)", or the phase after the download.
pub(super) fn progress_label(progress: &UpdateProgress) -> String {
    let mb = |bytes: u64| bytes as f64 / 1_048_576.0;
    match *progress {
        UpdateProgress::Downloading { received, total: 0 } => {
            t("update_downloading").replacen("{}", &format!("{:.1} MB", mb(received)), 1)
        }
        UpdateProgress::Downloading { received, total } => {
            let detail = format!(
                "{:.0}% ({:.1} / {:.1} MB)",
                progress.ratio() * 100.0,
                mb(received),
                mb(total)
            );
            t("update_downloading").replacen("{}", &detail, 1)
        }
        UpdateProgress::Verifying => t("update_verifying"),
        UpdateProgress::Installing => t("update_installing"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_follows_the_update_phase() {
        let at = |received, total| UpdateProgress::Downloading { received, total };
        assert!(progress_label(&at(3 * 1_048_576, 12 * 1_048_576)).contains("25% (3.0 / 12.0 MB)"));
        assert!(progress_label(&at(1_048_576 / 2, 0)).contains("0.5 MB"));
        assert_eq!(
            progress_label(&UpdateProgress::Verifying),
            t("update_verifying")
        );
        assert_eq!(
            progress_label(&UpdateProgress::Installing),
            t("update_installing")
        );
    }
}

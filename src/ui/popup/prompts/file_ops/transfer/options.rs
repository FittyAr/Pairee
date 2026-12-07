use crate::app::state::CopyMovePromptState as Prompt;
use crate::config::localization::t;
use crate::ui::popup::kit::{self, FocusStyles};
use crate::ui::text_width::{display_width, truncate_to_width};
use ratatui::{Frame, layout::Rect, style::Style, widgets::Paragraph};

const EXISTING_KEYS: [&str; Prompt::EXISTING_CHOICES] = [
    "opt_ask",
    "opt_overwrite",
    "opt_skip",
    "opt_overwrite_older",
    "opt_rename",
];
const SYMLINK_KEYS: [&str; Prompt::SYMLINK_CHOICES] =
    ["opt_copy_link", "opt_copy_target", "opt_skip_links"];

/// Option rows (chunks 1..=12): choices, checkboxes, filter and separators.
/// Chunk `n + 1` shows dialog row `n` for rows 1..=8; row 9 (filter) sits
/// below a separator in chunk 11.
pub fn render_options(
    f: &mut Frame,
    chunks: &[Rect],
    prompt: &Prompt,
    styles: FocusStyles,
    (width, theme): (u16, &crate::ui::resolved_theme::ResolvedTheme),
) {
    let focus = prompt.cursor_idx;
    let form = kit::mouse::FormFocus::new(Prompt::FORM, focus);
    let sep = Style::default().fg(theme.ui.warning);
    for chunk in [1, 10, 12] {
        f.render_widget(kit::separator(width, sep), chunks[chunk]);
    }

    let choice = |label: &str, keys: &[&str], value: usize| {
        let value = keys.get(value).map(|k| t(k)).unwrap_or_default();
        format!("{} {}", t(label), value)
    };
    let mut rows = vec![(
        Prompt::ROW_EXISTING,
        choice(
            "prompt_already_existing",
            &EXISTING_KEYS,
            prompt.already_existing,
        ),
    )];
    rows.extend(
        prompt
            .flags()
            .into_iter()
            .enumerate()
            .map(|(i, (on, key))| (Prompt::ROW_FIRST_FLAG + i, kit::checkbox_row(on, &t(key)))),
    );
    rows.push((
        Prompt::ROW_SYMLINKS,
        choice("prompt_symlinks", &SYMLINK_KEYS, prompt.symlink_mode),
    ));
    for (row, text) in rows {
        f.render_widget(
            Paragraph::new(text).style(styles.row(focus, row)),
            chunks[row + 1],
        );
        form.option(chunks[row + 1], row);
    }

    let filter = filter_row(prompt, usize::from(width));
    f.render_widget(
        Paragraph::new(filter).style(styles.row(focus, Prompt::ROW_FILTER)),
        chunks[11],
    );
    form.option(chunks[11], Prompt::ROW_FILTER);
}

/// `[x] Use filter [*.bak]` in `width` columns: a long mask is cut inside
/// its brackets, so the closing `]` always shows.
fn filter_row(prompt: &Prompt, width: usize) -> String {
    let check = kit::checkbox_row(prompt.use_filter, &t("prompt_use_filter"));
    if prompt.filter_mask.is_empty() {
        return check;
    }
    let room = width.saturating_sub(display_width(&check) + 3);
    let mask = truncate_to_width(&prompt.filter_mask, room);
    format!("{check} [{mask}]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_mask_keeps_its_closing_bracket() {
        let mut prompt = Prompt::new(
            crate::app::state::popup::TransferPromptOp::Copy,
            vec!["a".into()],
            "dst".into(),
        );
        prompt.use_filter = true;
        prompt.filter_mask = "*.bak".into();
        let check = kit::checkbox_row(true, &t("prompt_use_filter"));
        assert_eq!(filter_row(&prompt, 73), format!("{check} [*.bak]"));
        prompt.filter_mask = format!("{};*.bak", "*.x;".repeat(30));
        let row = filter_row(&prompt, 73);
        assert!(row.ends_with("…]"), "{row}");
        assert_eq!(display_width(&row), 73);
    }
}

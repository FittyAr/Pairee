use crate::config::localization::t;
use crate::ui::resolved_theme::ResolvedTheme;
use crate::ui::text_width::pad_to_width;
use ratatui::{
    style::{Modifier, Style},
    text::{Line, Span},
};

pub fn render_status_lines(
    entries: &[crate::git::status::GitFileStatus],
    cursor_idx: usize,
    scroll: usize,
    height: usize,
    theme: &ResolvedTheme,
) -> Vec<Line<'static>> {
    entries
        .iter()
        .enumerate()
        .skip(scroll)
        .take(height)
        .map(|(i, entry)| {
            let is_cursor = i == cursor_idx;
            let label_color = theme.git_status(&entry.kind);
            let (bg, fg) = theme.row_colors(is_cursor);
            // Colored parts take the row's text color on the cursor row,
            // where they would not read on the selection background.
            let tint = |color| if is_cursor { fg } else { color };
            let stage_label = column_label(
                if entry.is_staged && entry.is_unstaged {
                    Some("git_label_staged_partly")
                } else if entry.is_staged {
                    Some("git_label_staged")
                } else {
                    None
                },
                &["git_label_staged_partly", "git_label_staged"],
            );
            let stage_color = if entry.is_staged && entry.is_unstaged {
                theme.ui.accent
            } else if entry.is_staged {
                theme.ui.success
            } else {
                theme.ui.muted
            };
            Line::from(vec![
                Span::styled(
                    format!(" {} ", entry.kind.label()),
                    Style::default()
                        .fg(tint(label_color))
                        .bg(bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(stage_label, Style::default().fg(tint(stage_color)).bg(bg)),
                Span::styled(
                    format!(" {}", entry.path.clone()),
                    Style::default().fg(fg).bg(bg),
                ),
            ])
        })
        .collect()
}

/// What the log rows show besides hash, date, author and message.
#[derive(Debug, Clone, Copy)]
pub struct LogView {
    /// Branches and tags of each commit.
    pub refs: bool,
    /// The commit graph column.
    pub graph: bool,
}

pub fn render_log_lines(
    entries: &[crate::git::log::CommitInfo],
    (cursor_idx, scroll, height): (usize, usize, usize),
    view: LogView,
    theme: &ResolvedTheme,
) -> Vec<Line<'static>> {
    entries
        .iter()
        .enumerate()
        .skip(scroll)
        .take(height)
        .map(|(i, commit)| {
            let is_cursor = i == cursor_idx;
            let (bg, fg) = theme.row_colors(is_cursor);
            // Colored parts take the row's text color on the cursor row,
            // where they would not read on the selection background.
            let tint = |color| if is_cursor { fg } else { color };
            let mut spans = Vec::new();
            if view.graph {
                spans.push(Span::styled(
                    format!(" {}", commit.graph),
                    Style::default().fg(tint(theme.ui.info)).bg(bg),
                ));
            }
            spans.extend([
                Span::styled(
                    format!(" {} ", commit.hash_short.clone()),
                    Style::default()
                        .fg(tint(theme.ui.warning))
                        .bg(bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{} ", commit.date.clone()),
                    Style::default().fg(tint(theme.ui.accent)).bg(bg),
                ),
                Span::styled(
                    format!("{} ", pad_to_width(&commit.author, 20)),
                    Style::default().fg(tint(theme.ui.success)).bg(bg),
                ),
            ]);
            if view.refs && !commit.refs.is_empty() {
                spans.push(Span::styled(
                    format!("({}) ", commit.refs.join(", ")),
                    Style::default()
                        .fg(tint(theme.ui.warning))
                        .bg(bg)
                        .add_modifier(Modifier::BOLD),
                ));
            }
            spans.push(Span::styled(
                commit.message.clone(),
                Style::default().fg(fg).bg(bg),
            ));
            Line::from(spans)
        })
        .collect()
}

pub fn render_branch_lines(
    entries: &[crate::git::branches::BranchInfo],
    cursor_idx: usize,
    scroll: usize,
    height: usize,
    theme: &ResolvedTheme,
) -> Vec<Line<'static>> {
    entries
        .iter()
        .enumerate()
        .skip(scroll)
        .take(height)
        .map(|(i, branch)| {
            let is_cursor = i == cursor_idx;
            let (bg, fg) = theme.row_colors(is_cursor);
            // Colored parts take the row's text color on the cursor row,
            // where they would not read on the selection background.
            let tint = |color| if is_cursor { fg } else { color };
            let name_color = if branch.is_remote() {
                theme.ui.muted
            } else if branch.is_current {
                theme.ui.success
            } else {
                fg
            };
            let prefix = if branch.is_current { "* " } else { "  " };
            let type_label = column_label(
                branch.is_remote().then_some("git_label_remote"),
                &["git_label_remote"],
            );
            let sync_label = if !branch.is_remote() {
                if branch.ahead > 0 && branch.behind > 0 {
                    format!(" [↑{} ↓{}]", branch.ahead, branch.behind)
                } else if branch.ahead > 0 {
                    format!(" [↑{}]", branch.ahead)
                } else if branch.behind > 0 {
                    format!(" [↓{}]", branch.behind)
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            Line::from(vec![
                Span::styled(
                    format!(" {}", prefix),
                    Style::default().fg(tint(theme.ui.warning)).bg(bg),
                ),
                Span::styled(type_label, Style::default().fg(tint(theme.ui.muted)).bg(bg)),
                Span::styled(
                    branch.name.clone(),
                    Style::default().fg(tint(name_color)).bg(bg),
                ),
                Span::styled(
                    sync_label,
                    Style::default().fg(tint(theme.ui.accent)).bg(bg),
                ),
            ])
        })
        .collect()
}

pub fn render_stash_lines(
    entries: &[crate::git::stash::StashInfo],
    cursor_idx: usize,
    scroll: usize,
    height: usize,
    theme: &ResolvedTheme,
) -> Vec<Line<'static>> {
    entries
        .iter()
        .enumerate()
        .skip(scroll)
        .take(height)
        .map(|(i, stash)| {
            let is_cursor = i == cursor_idx;
            let (bg, fg) = theme.row_colors(is_cursor);
            // Colored parts take the row's text color on the cursor row,
            // where they would not read on the selection background.
            let tint = |color| if is_cursor { fg } else { color };
            let short_oid = if stash.oid.len() > 7 {
                &stash.oid[..7]
            } else {
                &stash.oid
            };
            Line::from(vec![
                Span::styled(
                    format!(" stash@{{{}}} ", stash.index),
                    Style::default()
                        .fg(tint(theme.ui.warning))
                        .bg(bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{} ", short_oid),
                    Style::default().fg(tint(theme.ui.muted)).bg(bg),
                ),
                Span::styled(stash.message.clone(), Style::default().fg(fg).bg(bg)),
            ])
        })
        .collect()
}

pub fn render_tag_lines(
    entries: &[crate::git::tags::TagInfo],
    cursor_idx: usize,
    scroll: usize,
    height: usize,
    theme: &ResolvedTheme,
) -> Vec<Line<'static>> {
    entries
        .iter()
        .enumerate()
        .skip(scroll)
        .take(height)
        .map(|(i, tag)| {
            let is_cursor = i == cursor_idx;
            let (bg, fg) = theme.row_colors(is_cursor);
            // Colored parts take the row's text color on the cursor row,
            // where they would not read on the selection background.
            let tint = |color| if is_cursor { fg } else { color };
            let short_oid = if tag.target_oid.len() > 7 {
                &tag.target_oid[..7]
            } else {
                &tag.target_oid
            };
            let msg = tag.message.as_deref().unwrap_or("");
            Line::from(vec![
                Span::styled(
                    format!("  {} ", tag.name),
                    Style::default()
                        .fg(tint(theme.ui.warning))
                        .bg(bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("[{}] ", short_oid),
                    Style::default().fg(tint(theme.ui.muted)).bg(bg),
                ),
                Span::styled(msg.to_string(), Style::default().fg(fg).bg(bg)),
            ])
        })
        .collect()
}

/// The translated label `shown` (blank for `None`) and a space, padded to
/// the widest label of `keys` so the names after it line up.
fn column_label(shown: Option<&str>, keys: &[&str]) -> String {
    use crate::ui::text_width::display_width;
    let width = keys
        .iter()
        .map(|key| display_width(&t(key)))
        .max()
        .unwrap_or(0);
    let text = shown.map(t).unwrap_or_default();
    let pad = width.saturating_sub(display_width(&text));
    format!("{text}{} ", " ".repeat(pad))
}

#[cfg(test)]
mod tests {
    use super::column_label;
    use crate::ui::text_width::display_width;

    #[test]
    fn stage_labels_line_up_whatever_their_translation() {
        let keys = ["git_label_staged_partly", "git_label_staged"];
        let widths: Vec<usize> = [Some(keys[0]), Some(keys[1]), None]
            .into_iter()
            .map(|shown| display_width(&column_label(shown, &keys)))
            .collect();
        assert!(widths.windows(2).all(|w| w[0] == w[1]), "{widths:?}");
    }
}

use crate::app::state::popup::TreeView;
use crate::config::localization::t;
use crate::ui::popup::centered_rect_in;
use crate::ui::popup::kit::{ListPopup, Scroll};
use crate::ui::popup::view::{DialogView, ViewCtx};
use ratatui::{Frame, style::Style};

impl DialogView for TreeView {
    fn render(&self, f: &mut Frame, cx: &ViewCtx<'_>) {
        let (theme, size) = (cx.theme, cx.area);
        let TreeView {
            nodes,
            cursor_idx,
            loading,
            ..
        } = self;
        let rows = nodes
            .iter()
            .zip(branches(nodes))
            .map(|(node, prefix)| {
                let style = if node.is_dir {
                    Style::default().fg(theme.ui.info)
                } else {
                    theme.popup_fg()
                };
                (format!("{prefix}{}", node.name), style)
            })
            .collect();
        ListPopup {
            area: centered_rect_in(55, 70, size),
            title: t("tree_view_title"),
            border: theme.ui.success,
            empty: loading.then(|| t("tree_view_loading")),
            header: Vec::new(),
            rows,
            cursor: *cursor_idx,
            scroll: Scroll::HalfPage,
            hint: Some(t("tree_view_hint")),
            scrollbar: None,
        }
        .render(f, theme);
    }
}

/// The tree lines in front of each node (`├─`, `└─` for the last child,
/// `│ ` under a folder whose siblings go on), so the nesting reads at a
/// glance; the top rows (the root and `..`) have none.
fn branches(nodes: &[crate::app::state::TreeNode]) -> Vec<String> {
    // Whether each node has a sibling further down, found from the end.
    let mut more = vec![false; nodes.len()];
    let mut seen: Vec<bool> = Vec::new();
    for (i, node) in nodes.iter().enumerate().rev() {
        seen.resize(node.depth + 1, false);
        more[i] = seen[node.depth];
        seen[node.depth] = true;
    }
    let mut open: Vec<bool> = Vec::new();
    nodes
        .iter()
        .zip(more)
        .map(|(node, more)| {
            if node.depth == 0 {
                return String::new();
            }
            open.resize(node.depth, false);
            let mut prefix: String = open[1..]
                .iter()
                .map(|&on| if on { "│ " } else { "  " })
                .collect();
            prefix.push_str(if more { "├─" } else { "└─" });
            open.push(more);
            prefix
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::branches;
    use crate::app::state::TreeNode;

    fn node(depth: usize) -> TreeNode {
        TreeNode {
            depth,
            name: String::new(),
            path: Default::default(),
            is_dir: true,
        }
    }

    #[test]
    fn nested_folders_get_tree_lines() {
        let nodes = [node(0), node(1), node(2), node(2), node(1), node(2)];
        assert_eq!(branches(&nodes), ["", "├─", "│ ├─", "│ └─", "└─", "  └─"]);
    }
}

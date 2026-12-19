use crate::app::state::TreeNode;
use std::path::Path;

/// Recursively builds tree nodes for the graphical tree navigator feature.
pub fn build_tree_nodes(root: &Path, depth: usize, max_depth: usize) -> Vec<TreeNode> {
    let mut nodes = Vec::new();

    if depth == 0 {
        nodes.push(TreeNode {
            depth: 0,
            name: root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| root.to_string_lossy().to_string()),
            path: root.to_path_buf(),
            is_dir: true,
        });
    }

    if depth >= max_depth {
        return nodes;
    }

    if let Ok(read_dir) = std::fs::read_dir(root) {
        let mut entries: Vec<_> = read_dir.flatten().collect();
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            // Folders only (a tree picks a folder), hidden ones left out.
            let is_dir = path.is_dir();
            if name.starts_with('.') || !is_dir {
                continue;
            }

            nodes.push(TreeNode {
                depth: depth + 1,
                name: name.clone(),
                path: path.clone(),
                is_dir,
            });

            if is_dir && depth + 1 < max_depth {
                // Only the top call adds its root node, so the children
                // are all entries (skipping one dropped each folder's first).
                nodes.extend(build_tree_nodes(&path, depth + 1, max_depth));
            }
        }
    }

    nodes
}

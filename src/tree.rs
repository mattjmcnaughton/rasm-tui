use crate::secrets::SecretSummary;

/// A node in the secrets tree
#[derive(Debug, Clone, PartialEq)]
pub enum TreeNode {
    /// A directory containing other nodes
    Directory {
        name: String,
        children: Vec<TreeNode>,
        expanded: bool,
    },
    /// A leaf secret
    Secret { name: String, full_name: String },
}

impl TreeNode {
    pub fn name(&self) -> &str {
        match self {
            TreeNode::Directory { name, .. } => name,
            TreeNode::Secret { name, .. } => name,
        }
    }

    pub fn is_directory(&self) -> bool {
        matches!(self, TreeNode::Directory { .. })
    }

    pub fn is_expanded(&self) -> bool {
        match self {
            TreeNode::Directory { expanded, .. } => *expanded,
            TreeNode::Secret { .. } => false,
        }
    }
}

/// The tree browser state
#[derive(Debug)]
pub struct Tree {
    pub roots: Vec<TreeNode>,
    pub cursor: usize,
}

/// A flattened view of the tree for rendering
#[derive(Debug, Clone, PartialEq)]
pub struct FlattenedNode {
    pub depth: usize,
    pub node_type: FlattenedNodeType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FlattenedNodeType {
    Directory { name: String, expanded: bool },
    Secret { name: String, full_name: String },
}

impl Tree {
    /// Build a tree from a list of secret summaries
    pub fn from_secrets(secrets: &[SecretSummary]) -> Self {
        let mut roots: Vec<TreeNode> = Vec::new();

        for secret in secrets {
            let parts: Vec<&str> = secret.name.split('/').collect();
            Self::insert_path(&mut roots, &parts, &secret.name);
        }

        // Sort all directories
        Self::sort_children(&mut roots);

        Tree { roots, cursor: 0 }
    }

    fn insert_path(nodes: &mut Vec<TreeNode>, parts: &[&str], full_name: &str) {
        if parts.is_empty() {
            return;
        }

        if parts.len() == 1 {
            // This is a leaf secret
            nodes.push(TreeNode::Secret {
                name: parts[0].to_string(),
                full_name: full_name.to_string(),
            });
            return;
        }

        // This is a directory path
        let dir_name = parts[0];
        let remaining = &parts[1..];

        // Find or create the directory
        let dir_pos = nodes.iter().position(|n| match n {
            TreeNode::Directory { name, .. } => name == dir_name,
            _ => false,
        });

        match dir_pos {
            Some(pos) => {
                if let TreeNode::Directory { children, .. } = &mut nodes[pos] {
                    Self::insert_path(children, remaining, full_name);
                }
            }
            None => {
                let mut children = Vec::new();
                Self::insert_path(&mut children, remaining, full_name);
                nodes.push(TreeNode::Directory {
                    name: dir_name.to_string(),
                    children,
                    expanded: false,
                });
            }
        }
    }

    fn sort_children(nodes: &mut [TreeNode]) {
        // Sort: directories first, then alphabetically
        nodes.sort_by(|a, b| match (a.is_directory(), b.is_directory()) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name().cmp(b.name()),
        });

        // Recursively sort children
        for node in nodes.iter_mut() {
            if let TreeNode::Directory { children, .. } = node {
                Self::sort_children(children);
            }
        }
    }

    /// Flatten the tree for rendering (only includes visible nodes)
    pub fn flatten(&self) -> Vec<FlattenedNode> {
        let mut result = Vec::new();
        Self::flatten_nodes(&self.roots, 0, &mut result);
        result
    }

    fn flatten_nodes(nodes: &[TreeNode], depth: usize, result: &mut Vec<FlattenedNode>) {
        for node in nodes {
            match node {
                TreeNode::Directory {
                    name,
                    children,
                    expanded,
                } => {
                    result.push(FlattenedNode {
                        depth,
                        node_type: FlattenedNodeType::Directory {
                            name: name.clone(),
                            expanded: *expanded,
                        },
                    });
                    if *expanded {
                        Self::flatten_nodes(children, depth + 1, result);
                    }
                }
                TreeNode::Secret { name, full_name } => {
                    result.push(FlattenedNode {
                        depth,
                        node_type: FlattenedNodeType::Secret {
                            name: name.clone(),
                            full_name: full_name.clone(),
                        },
                    });
                }
            }
        }
    }

    /// Get the total number of visible nodes
    pub fn visible_count(&self) -> usize {
        self.flatten().len()
    }

    /// Move cursor down (j)
    pub fn move_down(&mut self) {
        let count = self.visible_count();
        if count > 0 && self.cursor < count - 1 {
            self.cursor += 1;
        }
    }

    /// Move cursor up (k)
    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    /// Go to top (gg)
    pub fn go_to_top(&mut self) {
        self.cursor = 0;
    }

    /// Go to bottom (G)
    pub fn go_to_bottom(&mut self) {
        let count = self.visible_count();
        if count > 0 {
            self.cursor = count - 1;
        }
    }

    /// Toggle expand/collapse for directory (h for collapse, l for expand)
    pub fn toggle_expand(&mut self) {
        if let Some(TreeNode::Directory { expanded, .. }) = self.get_node_at_cursor_mut() {
            *expanded = !*expanded;
        }
    }

    /// Expand directory at cursor (l)
    pub fn expand(&mut self) {
        if let Some(TreeNode::Directory { expanded, .. }) = self.get_node_at_cursor_mut() {
            *expanded = true;
        }
    }

    /// Collapse directory at cursor (h)
    pub fn collapse(&mut self) {
        if let Some(TreeNode::Directory { expanded, .. }) = self.get_node_at_cursor_mut() {
            *expanded = false;
        }
    }

    /// Get the node at cursor position (mutable)
    fn get_node_at_cursor_mut(&mut self) -> Option<&mut TreeNode> {
        Self::get_node_at_index_mut(&mut self.roots, self.cursor, &mut 0)
    }

    fn get_node_at_index_mut<'a>(
        nodes: &'a mut [TreeNode],
        target: usize,
        current: &mut usize,
    ) -> Option<&'a mut TreeNode> {
        for node in nodes.iter_mut() {
            if *current == target {
                return Some(node);
            }
            *current += 1;

            if let TreeNode::Directory {
                children, expanded, ..
            } = node
            {
                if *expanded {
                    if let Some(found) = Self::get_node_at_index_mut(children, target, current) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }

    /// Get the flattened node at cursor
    pub fn selected(&self) -> Option<FlattenedNode> {
        let flat = self.flatten();
        flat.get(self.cursor).cloned()
    }

    /// Get the full secret name if a secret is selected
    pub fn selected_secret_name(&self) -> Option<String> {
        match self.selected()?.node_type {
            FlattenedNodeType::Secret { full_name, .. } => Some(full_name),
            FlattenedNodeType::Directory { .. } => None,
        }
    }

    /// Check if current selection is a directory
    pub fn is_directory_selected(&self) -> bool {
        matches!(
            self.selected().map(|n| n.node_type),
            Some(FlattenedNodeType::Directory { .. })
        )
    }

    /// Check if tree is empty
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_summary(name: &str) -> SecretSummary {
        SecretSummary {
            name: name.to_string(),
            arn: format!("arn:aws:secretsmanager:us-east-1:123456789012:secret:{name}"),
        }
    }

    #[test]
    fn test_from_secrets_flat() {
        let secrets = vec![make_summary("secret1"), make_summary("secret2")];
        let tree = Tree::from_secrets(&secrets);

        assert_eq!(tree.roots.len(), 2);
        assert!(matches!(&tree.roots[0], TreeNode::Secret { name, .. } if name == "secret1"));
        assert!(matches!(&tree.roots[1], TreeNode::Secret { name, .. } if name == "secret2"));
    }

    #[test]
    fn test_from_secrets_nested() {
        let secrets = vec![
            make_summary("prod/db/password"),
            make_summary("prod/api/key"),
            make_summary("staging/db/password"),
        ];
        let tree = Tree::from_secrets(&secrets);

        // Should have 2 root directories: prod, staging
        assert_eq!(tree.roots.len(), 2);
        assert!(matches!(&tree.roots[0], TreeNode::Directory { name, .. } if name == "prod"));
        assert!(matches!(&tree.roots[1], TreeNode::Directory { name, .. } if name == "staging"));
    }

    #[test]
    fn test_flatten_collapsed() {
        let secrets = vec![make_summary("prod/db/password"), make_summary("standalone")];
        let tree = Tree::from_secrets(&secrets);

        let flat = tree.flatten();
        // Should show: prod (collapsed), standalone
        assert_eq!(flat.len(), 2);
    }

    #[test]
    fn test_flatten_expanded() {
        let secrets = vec![make_summary("prod/db/password")];
        let mut tree = Tree::from_secrets(&secrets);

        // Expand prod
        tree.expand();

        let flat = tree.flatten();
        // Should show: prod (expanded), db (collapsed)
        assert_eq!(flat.len(), 2);

        // Expand db
        tree.move_down();
        tree.expand();

        let flat = tree.flatten();
        // Should show: prod, db, password
        assert_eq!(flat.len(), 3);
    }

    #[test]
    fn test_move_down() {
        let secrets = vec![make_summary("a"), make_summary("b"), make_summary("c")];
        let mut tree = Tree::from_secrets(&secrets);

        assert_eq!(tree.cursor, 0);
        tree.move_down();
        assert_eq!(tree.cursor, 1);
        tree.move_down();
        assert_eq!(tree.cursor, 2);
        tree.move_down(); // Should stay at 2
        assert_eq!(tree.cursor, 2);
    }

    #[test]
    fn test_move_up() {
        let secrets = vec![make_summary("a"), make_summary("b")];
        let mut tree = Tree::from_secrets(&secrets);

        tree.cursor = 1;
        tree.move_up();
        assert_eq!(tree.cursor, 0);
        tree.move_up(); // Should stay at 0
        assert_eq!(tree.cursor, 0);
    }

    #[test]
    fn test_go_to_top_bottom() {
        let secrets = vec![make_summary("a"), make_summary("b"), make_summary("c")];
        let mut tree = Tree::from_secrets(&secrets);

        tree.go_to_bottom();
        assert_eq!(tree.cursor, 2);

        tree.go_to_top();
        assert_eq!(tree.cursor, 0);
    }

    #[test]
    fn test_selected_secret_name() {
        let secrets = vec![make_summary("prod/db/password")];
        let mut tree = Tree::from_secrets(&secrets);

        // Cursor on directory
        assert!(tree.selected_secret_name().is_none());
        assert!(tree.is_directory_selected());

        // Expand and navigate to secret
        tree.expand();
        tree.move_down();
        tree.expand();
        tree.move_down();

        assert_eq!(
            tree.selected_secret_name(),
            Some("prod/db/password".to_string())
        );
        assert!(!tree.is_directory_selected());
    }

    #[test]
    fn test_collapse_expand() {
        let secrets = vec![make_summary("prod/secret")];
        let mut tree = Tree::from_secrets(&secrets);

        assert!(!tree.roots[0].is_expanded());

        tree.expand();
        assert!(tree.roots[0].is_expanded());

        tree.collapse();
        assert!(!tree.roots[0].is_expanded());
    }

    #[test]
    fn test_empty_tree() {
        let tree = Tree::from_secrets(&[]);
        assert!(tree.is_empty());
        assert_eq!(tree.visible_count(), 0);
        assert!(tree.selected().is_none());
    }

    #[test]
    fn test_directories_sorted_first() {
        let secrets = vec![
            make_summary("zebra"),
            make_summary("dir/secret"),
            make_summary("apple"),
        ];
        let tree = Tree::from_secrets(&secrets);

        // Directory should come first
        assert!(matches!(&tree.roots[0], TreeNode::Directory { name, .. } if name == "dir"));
        // Then alphabetical secrets
        assert!(matches!(&tree.roots[1], TreeNode::Secret { name, .. } if name == "apple"));
        assert!(matches!(&tree.roots[2], TreeNode::Secret { name, .. } if name == "zebra"));
    }
}

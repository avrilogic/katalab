// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn east_view(root: Option<Box<TreeNode>>) -> Vec<i64> {
    let mut seen = Vec::new();
    let mut level: Vec<&TreeNode> = root.as_deref().into_iter().collect();
    while let Some(last) = level.last() {
        seen.push(last.val);
        level = level.iter().flat_map(|n| [n.left.as_deref(), n.right.as_deref()]).flatten().collect();
    }
    seen
}

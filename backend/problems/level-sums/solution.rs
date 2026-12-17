// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn level_totals(root: Option<Box<TreeNode>>) -> Vec<i64> {
    let mut out = Vec::new();
    let mut level: Vec<&TreeNode> = root.as_deref().into_iter().collect();
    while !level.is_empty() {
        out.push(level.iter().map(|n| n.val).sum());
        level = level.iter().flat_map(|n| [n.left.as_deref(), n.right.as_deref()]).flatten().collect();
    }
    out
}

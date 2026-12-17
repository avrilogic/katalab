// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn evenly_grown(root: Option<Box<TreeNode>>) -> bool {
    // The height of n, or None if some fork below is uneven.
    fn even_height(n: &Option<Box<TreeNode>>) -> Option<i64> {
        let Some(n) = n else { return Some(0) };
        let (l, r) = (even_height(&n.left)?, even_height(&n.right)?);
        ((l - r).abs() <= 1).then_some(1 + l.max(r))
    }
    even_height(&root).is_some()
}

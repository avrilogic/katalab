// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn longest_walk(root: Option<Box<TreeNode>>) -> i64 {
    // Returns the height of n and keeps the longest walk through any chamber.
    fn height(n: &Option<Box<TreeNode>>, best: &mut i64) -> i64 {
        let Some(n) = n else { return 0 };
        let (l, r) = (height(&n.left, best), height(&n.right, best));
        *best = (*best).max(l + r);
        1 + l.max(r)
    }
    let mut best = 0;
    height(&root, &mut best);
    best
}

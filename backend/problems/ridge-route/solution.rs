// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn best_route(root: Option<Box<TreeNode>>) -> i64 {
    // The best score of a route that starts at n and goes down; keeps the best bend.
    fn gain(n: &Option<Box<TreeNode>>, best: &mut i64) -> i64 {
        let Some(n) = n else { return 0 };
        let l = gain(&n.left, best).max(0);
        let r = gain(&n.right, best).max(0);
        *best = (*best).max(n.val + l + r);
        n.val + l.max(r)
    }
    let mut best = root.as_ref().map_or(0, |n| n.val);
    gain(&root, &mut best);
    best
}

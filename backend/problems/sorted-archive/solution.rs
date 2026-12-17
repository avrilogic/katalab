// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn in_order(root: Option<Box<TreeNode>>) -> bool {
    // Whether every value below n lies strictly between lo and hi.
    fn within(n: &Option<Box<TreeNode>>, lo: Option<i64>, hi: Option<i64>) -> bool {
        let Some(n) = n else { return true };
        lo.is_none_or(|lo| n.val > lo)
            && hi.is_none_or(|hi| n.val < hi)
            && within(&n.left, lo, Some(n.val))
            && within(&n.right, Some(n.val), hi)
    }
    within(&root, None, None)
}

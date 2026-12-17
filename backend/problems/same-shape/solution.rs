// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn same_tree(left: Option<Box<TreeNode>>, right: Option<Box<TreeNode>>) -> bool {
    fn eq(a: &Option<Box<TreeNode>>, b: &Option<Box<TreeNode>>) -> bool {
        match (a, b) {
            (None, None) => true,
            (Some(x), Some(y)) => x.val == y.val && eq(&x.left, &y.left) && eq(&x.right, &y.right),
            _ => false,
        }
    }
    eq(&left, &right)
}

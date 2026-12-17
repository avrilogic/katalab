// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn tree_height(root: Option<Box<TreeNode>>) -> i64 {
    fn height(n: &Option<Box<TreeNode>>) -> i64 {
        match n {
            None => 0,
            Some(n) => 1 + height(&n.left).max(height(&n.right)),
        }
    }
    height(&root)
}

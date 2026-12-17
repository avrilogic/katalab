// The tree as KataLab hands it to you. Do not change it.
pub struct TreeNode {
    pub val: i64,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

fn kth_ticket(root: Option<Box<TreeNode>>, k: i64) -> i64 {
    let mut stack: Vec<&TreeNode> = Vec::new();
    let mut n = root.as_deref();
    let mut k = k;
    loop {
        while let Some(node) = n {
            stack.push(node);
            n = node.left.as_deref();
        }
        let Some(node) = stack.pop() else { return 0 };
        k -= 1;
        if k == 0 {
            return node.val;
        }
        n = node.right.as_deref();
    }
}

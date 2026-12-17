//go:build ignore

package main

// TreeNode is the tree as KataLab hands it to you. Do not change it.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// within tells whether every value below n lies strictly between lo and
// hi; nil is no bound.
func within(n *TreeNode, lo, hi *int) bool {
	if n == nil {
		return true
	}
	if (lo != nil && n.Val <= *lo) || (hi != nil && n.Val >= *hi) {
		return false
	}
	return within(n.Left, lo, &n.Val) && within(n.Right, &n.Val, hi)
}

func inOrder(root *TreeNode) bool {
	return within(root, nil, nil)
}

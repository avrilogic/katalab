//go:build ignore

package main

// TreeNode is the tree as KataLab hands it to you. Do not change it.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

func treeHeight(root *TreeNode) int {
	if root == nil {
		return 0
	}
	return 1 + max(treeHeight(root.Left), treeHeight(root.Right))
}

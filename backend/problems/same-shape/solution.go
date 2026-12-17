//go:build ignore

package main

// TreeNode is the tree as KataLab hands it to you. Do not change it.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

func sameTree(left *TreeNode, right *TreeNode) bool {
	if left == nil || right == nil {
		return left == right
	}
	return left.Val == right.Val && sameTree(left.Left, right.Left) && sameTree(left.Right, right.Right)
}

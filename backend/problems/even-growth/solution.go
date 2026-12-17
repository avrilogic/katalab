//go:build ignore

package main

// TreeNode is the tree as KataLab hands it to you. Do not change it.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

// evenHeight is the height of n, or -1 if some fork below is uneven.
func evenHeight(n *TreeNode) int {
	if n == nil {
		return 0
	}
	l, r := evenHeight(n.Left), evenHeight(n.Right)
	if l < 0 || r < 0 || l-r > 1 || r-l > 1 {
		return -1
	}
	return 1 + max(l, r)
}

func evenlyGrown(root *TreeNode) bool {
	return evenHeight(root) >= 0
}

//go:build ignore

package main

// TreeNode is the tree as KataLab hands it to you. Do not change it.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

func longestWalk(root *TreeNode) int {
	best := 0
	var height func(n *TreeNode) int
	height = func(n *TreeNode) int {
		if n == nil {
			return 0
		}
		l, r := height(n.Left), height(n.Right)
		best = max(best, l+r)
		return 1 + max(l, r)
	}
	height(root)
	return best
}

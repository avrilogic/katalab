//go:build ignore

package main

// TreeNode is the tree as KataLab hands it to you. Do not change it.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

func eastView(root *TreeNode) []int {
	seen := []int{}
	var level []*TreeNode
	if root != nil {
		level = []*TreeNode{root}
	}
	for len(level) > 0 {
		seen = append(seen, level[len(level)-1].Val)
		var next []*TreeNode
		for _, n := range level {
			for _, c := range []*TreeNode{n.Left, n.Right} {
				if c != nil {
					next = append(next, c)
				}
			}
		}
		level = next
	}
	return seen
}

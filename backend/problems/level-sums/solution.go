//go:build ignore

package main

// TreeNode is the tree as KataLab hands it to you. Do not change it.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}

func levelTotals(root *TreeNode) []int {
	out := []int{}
	var level []*TreeNode
	if root != nil {
		level = []*TreeNode{root}
	}
	for len(level) > 0 {
		sum := 0
		var next []*TreeNode
		for _, n := range level {
			sum += n.Val
			for _, c := range []*TreeNode{n.Left, n.Right} {
				if c != nil {
					next = append(next, c)
				}
			}
		}
		out = append(out, sum)
		level = next
	}
	return out
}

//go:build ignore

package main

func isTree(n int, pipes [][]int) bool {
	if len(pipes) != n-1 {
		return false
	}
	leader := make([]int, n)
	for i := range leader {
		leader[i] = i
	}
	find := func(x int) int {
		for leader[x] != x {
			leader[x] = leader[leader[x]]
			x = leader[x]
		}
		return x
	}
	for _, p := range pipes {
		a, b := find(p[0]), find(p[1])
		if a == b {
			return false
		}
		leader[a] = b
	}
	return true
}

//go:build ignore

package main

func countGroups(n int, links [][]int) int {
	leader, size := make([]int, n), make([]int, n)
	for i := range leader {
		leader[i], size[i] = i, 1
	}
	find := func(x int) int {
		for leader[x] != x {
			leader[x] = leader[leader[x]]
			x = leader[x]
		}
		return x
	}
	groups := n
	for _, l := range links {
		a, b := find(l[0]), find(l[1])
		if a == b {
			continue
		}
		if size[a] < size[b] {
			a, b = b, a
		}
		leader[b] = a
		size[a] += size[b]
		groups--
	}
	return groups
}

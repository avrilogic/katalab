//go:build ignore

package main

import "sort"

func cheapestNetwork(n int, cables [][]int) int {
	parent := make([]int, n)
	for i := range parent {
		parent[i] = i
	}
	var root func(int) int
	root = func(x int) int {
		for parent[x] != x {
			parent[x] = parent[parent[x]]
			x = parent[x]
		}
		return x
	}
	sorted := append([][]int(nil), cables...)
	sort.Slice(sorted, func(i, j int) bool { return sorted[i][2] < sorted[j][2] })
	total, links := 0, 0
	for _, c := range sorted {
		if ra, rb := root(c[0]), root(c[1]); ra != rb {
			parent[ra] = rb
			total += c[2]
			links++
		}
	}
	if links == n-1 {
		return total
	}
	return -1
}

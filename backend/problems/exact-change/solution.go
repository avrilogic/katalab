//go:build ignore

package main

import "sort"

func changeWays(coins []int, amount int) int {
	sorted := append([]int(nil), coins...)
	sort.Sort(sort.Reverse(sort.IntSlice(sorted)))
	var ways func(i, left int) int
	ways = func(i, left int) int {
		if left == 0 {
			return 1
		}
		if left < 0 || i == len(sorted) {
			return 0
		}
		return ways(i+1, left-sorted[i]) + ways(i+1, left)
	}
	return ways(0, amount)
}

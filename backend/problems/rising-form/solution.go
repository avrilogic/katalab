//go:build ignore

package main

import "sort"

func longestRise(points []int) int {
	var tails []int
	for _, p := range points {
		i := sort.SearchInts(tails, p)
		if i == len(tails) {
			tails = append(tails, p)
		} else {
			tails[i] = p
		}
	}
	return len(tails)
}

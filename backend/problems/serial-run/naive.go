//go:build ignore

package main

import "slices"

func longestRun(serials []int) int {
	best := 0
	for _, x := range serials {
		length := 1
		for slices.Contains(serials, x+length) {
			length++
		}
		best = max(best, length)
	}
	return best
}

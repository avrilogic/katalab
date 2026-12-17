//go:build ignore

package main

import "slices"

func trappedWater(stacks []int) int {
	water := 0
	for i, s := range stacks {
		left := slices.Max(stacks[:i+1])
		right := slices.Max(stacks[i:])
		water += min(left, right) - s
	}
	return water
}

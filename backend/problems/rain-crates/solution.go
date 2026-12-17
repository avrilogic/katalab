//go:build ignore

package main

func trappedWater(stacks []int) int {
	lo, hi := 0, len(stacks)-1
	left, right, water := 0, 0, 0
	for lo < hi {
		if stacks[lo] < stacks[hi] {
			left = max(left, stacks[lo])
			water += left - stacks[lo]
			lo++
		} else {
			right = max(right, stacks[hi])
			water += right - stacks[hi]
			hi--
		}
	}
	return water
}

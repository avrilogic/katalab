//go:build ignore

package main

func summitIndex(heights []int) int {
	lo, hi := 0, len(heights)-1
	for lo < hi {
		mid := lo + (hi-lo)/2
		if heights[mid] < heights[mid+1] {
			lo = mid + 1
		} else {
			hi = mid
		}
	}
	return lo
}

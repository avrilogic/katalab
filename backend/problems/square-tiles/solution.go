//go:build ignore

package main

func largestSide(tiles int) int {
	lo, hi := 0, tiles
	for lo < hi {
		mid := lo + (hi-lo+1)/2
		if mid <= tiles/mid {
			lo = mid
		} else {
			hi = mid - 1
		}
	}
	return lo
}

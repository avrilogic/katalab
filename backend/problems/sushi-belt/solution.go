//go:build ignore

package main

func cheapestPlate(prices []int) int {
	lo, hi := 0, len(prices)-1
	for lo < hi {
		mid := lo + (hi-lo)/2
		if prices[mid] > prices[hi] {
			lo = mid + 1
		} else {
			hi = mid
		}
	}
	return prices[lo]
}

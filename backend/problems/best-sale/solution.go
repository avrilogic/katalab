//go:build ignore

package main

import "math"

func bestProfit(prices []int) int {
	best, low := 0, math.MaxInt
	for _, p := range prices {
		if low != math.MaxInt {
			best = max(best, p-low)
		}
		low = min(low, p)
	}
	return best
}

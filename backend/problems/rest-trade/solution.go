//go:build ignore

package main

func bestWithRest(prices []int) int {
	if len(prices) == 0 {
		return 0
	}
	hold, sold, free := -prices[0], 0, 0
	for _, p := range prices[1:] {
		hold, sold, free = max(hold, free-p), hold+p, max(free, sold)
	}
	return max(sold, free)
}

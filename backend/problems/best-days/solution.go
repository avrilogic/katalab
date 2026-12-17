//go:build ignore

package main

func bestDays(balance []int, k int) int {
	total := 0
	for _, b := range balance[:k] {
		total += b
	}
	best := total
	for i := k; i < len(balance); i++ {
		total += balance[i] - balance[i-k]
		best = max(best, total)
	}
	return best
}

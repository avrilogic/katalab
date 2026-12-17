//go:build ignore

package main

func bestBypass(gains []int) int {
	n := len(gains)
	left := make([]int, n)
	for i := range left {
		left[i] = 1
		if i > 0 {
			left[i] = left[i-1] * gains[i-1]
		}
	}
	best, bestGain, right := 0, 0, 1
	for i := n - 1; i >= 0; i-- {
		if gain := left[i] * right; i == n-1 || gain >= bestGain {
			best, bestGain = i, gain
		}
		right *= gains[i]
	}
	return best
}

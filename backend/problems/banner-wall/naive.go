//go:build ignore

package main

func largestBanner(heights []int) int {
	best := 0
	for i := range heights {
		lowest := heights[i]
		for j := i; j < len(heights); j++ {
			lowest = min(lowest, heights[j])
			best = max(best, lowest*(j-i+1))
		}
	}
	return best
}

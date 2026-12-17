//go:build ignore

package main

func widestXor(seeds []int) int {
	best := 0
	for i := range seeds {
		for j := i + 1; j < len(seeds); j++ {
			best = max(best, seeds[i]^seeds[j])
		}
	}
	return best
}

//go:build ignore

package main

func windowPeaks(waves []int, k int) []int {
	out := []int{}
	for i := 0; i+k <= len(waves); i++ {
		top := waves[i]
		for j := i + 1; j < i+k; j++ {
			if waves[j] > top {
				top = waves[j]
			}
		}
		out = append(out, top)
	}
	return out
}

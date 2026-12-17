//go:build ignore

package main

func windowPeaks(waves []int, k int) []int {
	out := []int{}
	window := []int{}
	for i, h := range waves {
		for len(window) > 0 && waves[window[len(window)-1]] <= h {
			window = window[:len(window)-1]
		}
		window = append(window, i)
		if window[0] <= i-k {
			window = window[1:]
		}
		if i >= k-1 {
			out = append(out, waves[window[0]])
		}
	}
	return out
}

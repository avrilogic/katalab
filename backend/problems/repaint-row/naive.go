//go:build ignore

package main

func longestRepaint(fence string, k int) int {
	best := 0
	for start := 0; start < len(fence); start++ {
		var count [26]int
		top := 0
		for end := start; end < len(fence); end++ {
			c := fence[end] - 'A'
			count[c]++
			top = max(top, count[c])
			if end-start+1-top <= k {
				best = max(best, end-start+1)
			}
		}
	}
	return best
}

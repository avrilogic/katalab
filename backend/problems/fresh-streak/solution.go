//go:build ignore

package main

func longestFresh(log string) int {
	last := map[byte]int{}
	best, start := 0, 0
	for i := 0; i < len(log); i++ {
		if p, ok := last[log[i]]; ok && p >= start {
			start = p + 1
		}
		last[log[i]] = i
		best = max(best, i-start+1)
	}
	return best
}

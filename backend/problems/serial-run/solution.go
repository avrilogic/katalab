//go:build ignore

package main

func longestRun(serials []int) int {
	have := make(map[int]bool, len(serials))
	for _, s := range serials {
		have[s] = true
	}
	best := 0
	for x := range have {
		if have[x-1] {
			continue
		}
		length := 1
		for have[x+length] {
			length++
		}
		best = max(best, length)
	}
	return best
}

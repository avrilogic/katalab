//go:build ignore

package main

func kthLoudest(levels []int, k int) int {
	rest := append([]int(nil), levels...)
	for round := 1; round < k; round++ {
		at := 0
		for i := range rest {
			if rest[i] > rest[at] {
				at = i
			}
		}
		rest[at] = rest[len(rest)-1]
		rest = rest[:len(rest)-1]
	}
	best := rest[0]
	for _, v := range rest {
		best = max(best, v)
	}
	return best
}

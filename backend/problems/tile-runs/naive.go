//go:build ignore

package main

func allInRuns(tiles []int, w int) bool {
	rest := append([]int(nil), tiles...)
	for len(rest) > 0 {
		start := rest[0]
		for _, t := range rest {
			start = min(start, t)
		}
		for v := start; v < start+w; v++ {
			i := 0
			for i < len(rest) && rest[i] != v {
				i++
			}
			if i == len(rest) {
				return false
			}
			rest[i] = rest[len(rest)-1]
			rest = rest[:len(rest)-1]
		}
	}
	return true
}

//go:build ignore

package main

import "slices"

func fewestRafts(weights []int, limit int) int {
	w := slices.Clone(weights)
	slices.Sort(w)
	rafts := 0
	for lo, hi := 0, len(w)-1; lo <= hi; hi-- {
		if lo < hi && w[lo]+w[hi] <= limit {
			lo++
		}
		rafts++
	}
	return rafts
}

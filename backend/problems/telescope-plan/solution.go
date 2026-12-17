//go:build ignore

package main

import (
	"cmp"
	"slices"
)

type observation struct{ start, end int }

func allFit(starts []int, lengths []int) bool {
	slots := make([]observation, len(starts))
	for i, s := range starts {
		slots[i] = observation{s, s + lengths[i]}
	}
	slices.SortFunc(slots, func(a, b observation) int { return cmp.Compare(a.start, b.start) })
	for i := 1; i < len(slots); i++ {
		if slots[i-1].end > slots[i].start {
			return false
		}
	}
	return true
}

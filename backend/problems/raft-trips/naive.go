//go:build ignore

package main

import "slices"

func fewestRafts(weights []int, limit int) int {
	w := slices.Clone(weights)
	rafts := 0
	for len(w) > 0 {
		i := slices.Index(w, slices.Max(w))
		heavy := w[i]
		w = slices.Delete(w, i, i+1)
		rafts++
		if len(w) > 0 && heavy+slices.Min(w) <= limit {
			j := slices.Index(w, slices.Min(w))
			w = slices.Delete(w, j, j+1)
		}
	}
	return rafts
}

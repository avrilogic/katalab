//go:build ignore

package main

import "slices"

func medianTotal(guesses []int) int {
	total := 0
	for m := 1; m <= len(guesses); m++ {
		sorted := slices.Clone(guesses[:m])
		slices.Sort(sorted)
		total += sorted[(m-1)/2]
	}
	return total
}

//go:build ignore

package main

func sortedSquares(offsets []int) []int {
	out := make([]int, len(offsets))
	lo, hi := 0, len(offsets)-1
	for at := len(out) - 1; at >= 0; at-- {
		a, b := offsets[lo]*offsets[lo], offsets[hi]*offsets[hi]
		if a > b {
			out[at] = a
			lo++
		} else {
			out[at] = b
			hi--
		}
	}
	return out
}

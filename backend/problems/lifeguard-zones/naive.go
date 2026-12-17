//go:build ignore

package main

func narrowestTotal(starts []int, widths []int, swimmers []int) int {
	total := 0
	for _, q := range swimmers {
		best := -1
		for i, start := range starts {
			if start <= q && q < start+widths[i] && (best == -1 || widths[i] < best) {
				best = widths[i]
			}
		}
		total += best
	}
	return total
}

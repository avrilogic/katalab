//go:build ignore

package main

func bestStretch(changes []int) int {
	best := changes[0]
	for i := range changes {
		total := 0
		for _, c := range changes[i:] {
			total += c
			best = max(best, total)
		}
	}
	return best
}

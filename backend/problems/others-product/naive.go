//go:build ignore

package main

func bestBypass(gains []int) int {
	best, bestGain := 0, 0
	for i := range gains {
		gain := 1
		for j, g := range gains {
			if j != i {
				gain *= g
			}
		}
		if i == 0 || gain > bestGain {
			best, bestGain = i, gain
		}
	}
	return best
}

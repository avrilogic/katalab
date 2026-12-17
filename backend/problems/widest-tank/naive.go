//go:build ignore

package main

func widestTank(walls []int) int {
	best := 0
	for i := range walls {
		for j := i + 1; j < len(walls); j++ {
			best = max(best, (j-i)*min(walls[i], walls[j]))
		}
	}
	return best
}

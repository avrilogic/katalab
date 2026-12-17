//go:build ignore

package main

func widestTank(walls []int) int {
	i, j, best := 0, len(walls)-1, 0
	for i < j {
		best = max(best, (j-i)*min(walls[i], walls[j]))
		if walls[i] < walls[j] {
			i++
		} else {
			j--
		}
	}
	return best
}

//go:build ignore

package main

func bestRoute(donations []int) int {
	before, best := 0, 0
	for _, d := range donations {
		before, best = best, max(best, before+d)
	}
	return best
}

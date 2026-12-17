//go:build ignore

package main

func bestCircle(visitors []int) int {
	n := len(visitors)
	if n == 1 {
		return visitors[0]
	}
	best := 0
	for cut := range n {
		take, skip := 0, 0
		for k := 1; k < n; k++ {
			v := visitors[(cut+k)%n]
			take, skip = skip+v, max(take, skip)
		}
		best = max(best, take, skip)
	}
	return best
}

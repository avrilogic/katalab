//go:build ignore

package main

func longestRise(points []int) int {
	best := make([]int, len(points))
	most := 0
	for i := range points {
		best[i] = 1
		for j := range i {
			if points[j] < points[i] && best[j]+1 > best[i] {
				best[i] = best[j] + 1
			}
		}
		most = max(most, best[i])
	}
	return most
}

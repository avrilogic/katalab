//go:build ignore

package main

func fewestStickers(points []int) int {
	n := len(points)
	give := make([]int, n)
	for i := range give {
		give[i] = 1
	}
	for i := 0; i < n; {
		if i > 0 && points[i] > points[i-1] && give[i] <= give[i-1] {
			give[i] = give[i-1] + 1
			i = 0
		} else if i+1 < n && points[i] > points[i+1] && give[i] <= give[i+1] {
			give[i] = give[i+1] + 1
			i = 0
		} else {
			i++
		}
	}
	total := 0
	for _, g := range give {
		total += g
	}
	return total
}

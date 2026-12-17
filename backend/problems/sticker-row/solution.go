//go:build ignore

package main

func fewestStickers(points []int) int {
	n := len(points)
	give := make([]int, n)
	for i := range give {
		give[i] = 1
		if i > 0 && points[i] > points[i-1] {
			give[i] = give[i-1] + 1
		}
	}
	total := 0
	for i := n - 1; i >= 0; i-- {
		if i+1 < n && points[i] > points[i+1] {
			give[i] = max(give[i], give[i+1]+1)
		}
		total += give[i]
	}
	return total
}

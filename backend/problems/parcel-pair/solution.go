//go:build ignore

package main

func parcelPair(weights []int, limit int) []int {
	first := map[int]int{}
	for j, w := range weights {
		if i, ok := first[limit-w]; ok {
			return []int{i, j}
		}
		if _, ok := first[w]; !ok {
			first[w] = j
		}
	}
	return []int{}
}

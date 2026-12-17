//go:build ignore

package main

func cutTrain(wagons string) []int {
	var last [256]int
	for i := 0; i < len(wagons); i++ {
		last[wagons[i]] = i
	}
	parts := []int{}
	start, end := 0, 0
	for i := 0; i < len(wagons); i++ {
		end = max(end, last[wagons[i]])
		if i == end {
			parts = append(parts, end-start+1)
			start = i + 1
		}
	}
	return parts
}

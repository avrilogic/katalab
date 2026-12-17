//go:build ignore

package main

func sharedMinutes(first [][]int, second [][]int) int {
	i, j, total := 0, 0, 0
	for i < len(first) && j < len(second) {
		start := max(first[i][0], second[j][0])
		end := min(first[i][1], second[j][1])
		total += max(end-start, 0)
		if first[i][1] < second[j][1] {
			i++
		} else {
			j++
		}
	}
	return total
}

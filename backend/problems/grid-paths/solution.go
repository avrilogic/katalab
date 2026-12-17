//go:build ignore

package main

func gridPaths(floor [][]int) int {
	if len(floor) == 0 || len(floor[0]) == 0 {
		return 0
	}
	cols := len(floor[0])
	row := make([]int, cols)
	row[0] = 1
	for _, line := range floor {
		for c := 0; c < cols; c++ {
			if line[c] == 1 {
				row[c] = 0
			} else if c > 0 {
				row[c] += row[c-1]
			}
		}
	}
	return row[cols-1]
}

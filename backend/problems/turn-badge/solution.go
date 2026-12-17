//go:build ignore

package main

import "slices"

func turnRight(picture [][]int) [][]int {
	n := len(picture)
	for r := range n {
		for c := r + 1; c < n; c++ {
			picture[r][c], picture[c][r] = picture[c][r], picture[r][c]
		}
	}
	for _, row := range picture {
		slices.Reverse(row)
	}
	return picture
}

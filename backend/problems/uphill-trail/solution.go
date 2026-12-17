//go:build ignore

package main

import "sort"

func longestTrail(heights [][]int) int {
	rows := len(heights)
	if rows == 0 {
		return 0
	}
	cols := len(heights[0])
	order := make([][2]int, 0, rows*cols)
	up := make([][]int, rows)
	for r := range up {
		up[r] = make([]int, cols)
		for c := range cols {
			order = append(order, [2]int{r, c})
		}
	}
	sort.Slice(order, func(i, j int) bool {
		return heights[order[i][0]][order[i][1]] > heights[order[j][0]][order[j][1]]
	})
	best := 0
	for _, s := range order {
		r, c := s[0], s[1]
		up[r][c] = 1
		for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
			y, x := r+d[0], c+d[1]
			if y >= 0 && y < rows && x >= 0 && x < cols && heights[y][x] > heights[r][c] {
				up[r][c] = max(up[r][c], up[y][x]+1)
			}
		}
		best = max(best, up[r][c])
	}
	return best
}

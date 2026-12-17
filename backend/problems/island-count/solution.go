//go:build ignore

package main

func countIslands(chart [][]int) int {
	rows := len(chart)
	if rows == 0 {
		return 0
	}
	cols := len(chart[0])
	seen := make([][]bool, rows)
	for i := range seen {
		seen[i] = make([]bool, cols)
	}
	count := 0
	for r := 0; r < rows; r++ {
		for c := 0; c < cols; c++ {
			if chart[r][c] != 1 || seen[r][c] {
				continue
			}
			count++
			seen[r][c] = true
			stack := [][2]int{{r, c}}
			for len(stack) > 0 {
				p := stack[len(stack)-1]
				stack = stack[:len(stack)-1]
				for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
					y, x := p[0]+d[0], p[1]+d[1]
					if y >= 0 && y < rows && x >= 0 && x < cols && chart[y][x] == 1 && !seen[y][x] {
						seen[y][x] = true
						stack = append(stack, [2]int{y, x})
					}
				}
			}
		}
	}
	return count
}

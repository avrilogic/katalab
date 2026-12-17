//go:build ignore

package main

func largestGrove(survey [][]int) int {
	rows := len(survey)
	if rows == 0 {
		return 0
	}
	cols := len(survey[0])
	seen := make([][]bool, rows)
	for i := range seen {
		seen[i] = make([]bool, cols)
	}
	best := 0
	for r := 0; r < rows; r++ {
		for c := 0; c < cols; c++ {
			if survey[r][c] != 1 || seen[r][c] {
				continue
			}
			seen[r][c] = true
			stack, size := [][2]int{{r, c}}, 0
			for len(stack) > 0 {
				p := stack[len(stack)-1]
				stack = stack[:len(stack)-1]
				size++
				for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
					y, x := p[0]+d[0], p[1]+d[1]
					if y >= 0 && y < rows && x >= 0 && x < cols && survey[y][x] == 1 && !seen[y][x] {
						seen[y][x] = true
						stack = append(stack, [2]int{y, x})
					}
				}
			}
			best = max(best, size)
		}
	}
	return best
}

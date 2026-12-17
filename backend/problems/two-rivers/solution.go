//go:build ignore

package main

func bothRivers(heights [][]int) int {
	rows := len(heights)
	if rows == 0 {
		return 0
	}
	cols := len(heights[0])
	reach := func(starts [][2]int) [][]bool {
		seen := make([][]bool, rows)
		for i := range seen {
			seen[i] = make([]bool, cols)
		}
		var stack [][2]int
		for _, s := range starts {
			if !seen[s[0]][s[1]] {
				seen[s[0]][s[1]] = true
				stack = append(stack, s)
			}
		}
		for len(stack) > 0 {
			p := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
				y, x := p[0]+d[0], p[1]+d[1]
				if y >= 0 && y < rows && x >= 0 && x < cols && !seen[y][x] && heights[y][x] >= heights[p[0]][p[1]] {
					seen[y][x] = true
					stack = append(stack, [2]int{y, x})
				}
			}
		}
		return seen
	}
	var west, east [][2]int
	for c := 0; c < cols; c++ {
		west = append(west, [2]int{0, c})
		east = append(east, [2]int{rows - 1, c})
	}
	for r := 0; r < rows; r++ {
		west = append(west, [2]int{r, 0})
		east = append(east, [2]int{r, cols - 1})
	}
	wend, ost := reach(west), reach(east)
	count := 0
	for r := range wend {
		for c := range wend[r] {
			if wend[r][c] && ost[r][c] {
				count++
			}
		}
	}
	return count
}

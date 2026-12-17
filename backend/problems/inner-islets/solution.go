//go:build ignore

package main

func innerIslets(photo [][]int) int {
	rows := len(photo)
	if rows == 0 {
		return 0
	}
	cols := len(photo[0])
	seen := make([][]bool, rows)
	for i := range seen {
		seen[i] = make([]bool, cols)
	}
	fill := func(r, c int) {
		seen[r][c] = true
		stack := [][2]int{{r, c}}
		for len(stack) > 0 {
			p := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
				y, x := p[0]+d[0], p[1]+d[1]
				if y >= 0 && y < rows && x >= 0 && x < cols && photo[y][x] == 1 && !seen[y][x] {
					seen[y][x] = true
					stack = append(stack, [2]int{y, x})
				}
			}
		}
	}
	for r := 0; r < rows; r++ {
		for c := 0; c < cols; c++ {
			onEdge := r == 0 || r == rows-1 || c == 0 || c == cols-1
			if onEdge && photo[r][c] == 1 && !seen[r][c] {
				fill(r, c)
			}
		}
	}
	count := 0
	for r := 0; r < rows; r++ {
		for c := 0; c < cols; c++ {
			if photo[r][c] == 1 && !seen[r][c] {
				count++
				fill(r, c)
			}
		}
	}
	return count
}

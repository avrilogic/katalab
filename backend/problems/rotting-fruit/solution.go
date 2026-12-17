//go:build ignore

package main

func minutesToMould(tray [][]int) int {
	rows := len(tray)
	cols := 0
	if rows > 0 {
		cols = len(tray[0])
	}
	g := make([][]int, rows)
	var queue [][2]int
	fresh := 0
	for r := range tray {
		g[r] = append([]int(nil), tray[r]...)
		for c, v := range g[r] {
			if v == 2 {
				queue = append(queue, [2]int{r, c})
			} else if v == 1 {
				fresh++
			}
		}
	}
	minutes := 0
	for len(queue) > 0 && fresh > 0 {
		minutes++
		var next [][2]int
		for _, p := range queue {
			for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
				r, c := p[0]+d[0], p[1]+d[1]
				if r >= 0 && r < rows && c >= 0 && c < cols && g[r][c] == 1 {
					g[r][c] = 2
					fresh--
					next = append(next, [2]int{r, c})
				}
			}
		}
		queue = next
	}
	if fresh > 0 {
		return -1
	}
	return minutes
}

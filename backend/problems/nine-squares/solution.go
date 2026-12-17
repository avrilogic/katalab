//go:build ignore

package main

import "math/bits"

func fillGrid(grid [][]int) [][]int {
	var rows, cols, boxes [9]uint
	g := make([][]int, 9)
	mark := func(r, c, d int, on bool) {
		bit := uint(1) << d
		b := r/3*3 + c/3
		if on {
			rows[r], cols[c], boxes[b] = rows[r]|bit, cols[c]|bit, boxes[b]|bit
			g[r][c] = d
		} else {
			rows[r], cols[c], boxes[b] = rows[r]&^bit, cols[c]&^bit, boxes[b]&^bit
			g[r][c] = 0
		}
	}
	for r := range g {
		g[r] = make([]int, 9)
		for c, d := range grid[r] {
			if d != 0 {
				mark(r, c, d, true)
			}
		}
	}
	var solve func() bool
	solve = func() bool {
		br, bc, bfree, bcount := -1, -1, uint(0), 10
		for r := 0; r < 9; r++ {
			for c := 0; c < 9; c++ {
				if g[r][c] != 0 {
					continue
				}
				free := ^(rows[r] | cols[c] | boxes[r/3*3+c/3]) & 0x3FE
				if n := bits.OnesCount(free); n < bcount {
					br, bc, bfree, bcount = r, c, free, n
				}
			}
		}
		if br < 0 {
			return true
		}
		for d := 1; d <= 9; d++ {
			if bfree&(1<<d) != 0 {
				mark(br, bc, d, true)
				if solve() {
					return true
				}
				mark(br, bc, d, false)
			}
		}
		return false
	}
	solve()
	return g
}

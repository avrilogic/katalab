//go:build ignore

package main

func fitsRules(grid [][]int) bool {
	var rows, cols, boxes [9]uint16
	for r, row := range grid {
		for c, d := range row {
			if d == 0 {
				continue
			}
			bit := uint16(1) << d
			b := r/3*3 + c/3
			if (rows[r]|cols[c]|boxes[b])&bit != 0 {
				return false
			}
			rows[r] |= bit
			cols[c] |= bit
			boxes[b] |= bit
		}
	}
	return true
}

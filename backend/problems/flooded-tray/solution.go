//go:build ignore

package main

import "slices"

func afterFlood(tray [][]int) [][]int {
	if len(tray) == 0 {
		return tray
	}
	rows, cols := len(tray), len(tray[0])
	firstRow := slices.Contains(tray[0], 0)
	firstCol := false
	for _, row := range tray {
		firstCol = firstCol || row[0] == 0
	}
	for r := 1; r < rows; r++ {
		for c := 1; c < cols; c++ {
			if tray[r][c] == 0 {
				tray[r][0], tray[0][c] = 0, 0
			}
		}
	}
	for r := 1; r < rows; r++ {
		for c := 1; c < cols; c++ {
			if tray[r][0] == 0 || tray[0][c] == 0 {
				tray[r][c] = 0
			}
		}
	}
	if firstRow {
		clear(tray[0])
	}
	if firstCol {
		for _, row := range tray {
			row[0] = 0
		}
	}
	return tray
}

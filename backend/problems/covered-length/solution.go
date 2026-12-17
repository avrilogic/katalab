//go:build ignore

package main

import (
	"math"
	"sort"
)

func paintedLength(strokes [][]int) int {
	sorted := append([][]int(nil), strokes...)
	sort.Slice(sorted, func(i, j int) bool { return sorted[i][0] < sorted[j][0] })
	total, end := 0, math.MinInt
	for _, s := range sorted {
		if s[0] > end {
			total += s[1] - s[0]
			end = s[1]
		} else if s[1] > end {
			total += s[1] - end
			end = s[1]
		}
	}
	return total
}

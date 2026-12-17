//go:build ignore

package main

import (
	"math"
	"sort"
)

func fewestCancellations(bookings [][]int) int {
	sorted := append([][]int(nil), bookings...)
	sort.Slice(sorted, func(i, j int) bool { return sorted[i][1] < sorted[j][1] })
	kept, end := 0, math.MinInt
	for _, b := range sorted {
		if b[0] >= end {
			kept++
			end = b[1]
		}
	}
	return len(sorted) - kept
}

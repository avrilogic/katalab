//go:build ignore

package main

func hasBox(shelves [][]int, wanted int) bool {
	if len(shelves) == 0 || len(shelves[0]) == 0 {
		return false
	}
	cols := len(shelves[0])
	lo, hi := 0, len(shelves)*cols
	for lo < hi {
		mid := lo + (hi-lo)/2
		v := shelves[mid/cols][mid%cols]
		switch {
		case v == wanted:
			return true
		case v < wanted:
			lo = mid + 1
		default:
			hi = mid
		}
	}
	return false
}

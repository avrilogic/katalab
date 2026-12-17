//go:build ignore

package main

func findShelf(labels []int, wanted int) int {
	lo, hi := 0, len(labels)
	for lo < hi {
		mid := lo + (hi-lo)/2
		switch {
		case labels[mid] == wanted:
			return mid
		case labels[mid] < wanted:
			lo = mid + 1
		default:
			hi = mid
		}
	}
	return -1
}

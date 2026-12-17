//go:build ignore

package main

func findSeat(seats []int, wanted int) int {
	lo, hi := 0, len(seats)-1
	for lo <= hi {
		mid := lo + (hi-lo)/2
		switch {
		case seats[mid] == wanted:
			return mid
		case seats[lo] <= seats[mid]:
			if seats[lo] <= wanted && wanted < seats[mid] {
				hi = mid - 1
			} else {
				lo = mid + 1
			}
		default:
			if seats[mid] < wanted && wanted <= seats[hi] {
				lo = mid + 1
			} else {
				hi = mid - 1
			}
		}
	}
	return -1
}

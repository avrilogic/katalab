//go:build ignore

package main

func daysNeeded(crates []int, limit int) int {
	count, load := 1, 0
	for _, w := range crates {
		if load+w > limit {
			count++
			load = 0
		}
		load += w
	}
	return count
}

func smallestLoad(crates []int, days int) int {
	lo, hi := 0, 0
	for _, w := range crates {
		lo = max(lo, w)
		hi += w
	}
	for lo < hi {
		mid := lo + (hi-lo)/2
		if daysNeeded(crates, mid) <= days {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	return lo
}

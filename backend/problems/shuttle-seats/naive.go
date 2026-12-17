//go:build ignore

package main

func seatsEnough(capacity int, groups []int, boards []int, rides []int) bool {
	for _, b := range boards {
		load := 0
		for i, people := range groups {
			if boards[i] <= b && b < boards[i]+rides[i] {
				load += people
			}
		}
		if load > capacity {
			return false
		}
	}
	return true
}

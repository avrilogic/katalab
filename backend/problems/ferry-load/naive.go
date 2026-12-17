//go:build ignore

package main

func smallestLoad(crates []int, days int) int {
	limit := 0
	for _, w := range crates {
		limit = max(limit, w)
	}
	for ; ; limit++ {
		count, load := 1, 0
		for _, w := range crates {
			if load+w > limit {
				count++
				load = 0
			}
			load += w
		}
		if count <= days {
			return limit
		}
	}
}

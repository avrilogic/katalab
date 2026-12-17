//go:build ignore

package main

func shortestShift(target int, loads []int) int {
	best, total, start := 0, 0, 0
	for end, n := range loads {
		total += n
		for total >= target {
			if l := end - start + 1; best == 0 || l < best {
				best = l
			}
			total -= loads[start]
			start++
		}
	}
	return best
}

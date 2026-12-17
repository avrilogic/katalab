//go:build ignore

package main

func shortestShift(target int, loads []int) int {
	best := 0
	for i := range loads {
		total := 0
		for j := i; j < len(loads); j++ {
			total += loads[j]
			if total >= target {
				if l := j - i + 1; best == 0 || l < best {
					best = l
				}
				break
			}
		}
	}
	return best
}

//go:build ignore

package main

func countEndings(moves []int, target int) int {
	total := 0
	for _, m := range moves {
		total += m
	}
	if target > total || target < -total {
		return 0
	}
	ways := make([]int, 2*total+1)
	ways[total] = 1
	for _, m := range moves {
		after := make([]int, len(ways))
		for p, w := range ways {
			if w == 0 {
				continue
			}
			if p+m < len(ways) {
				after[p+m] += w
			}
			if p >= m {
				after[p-m] += w
			}
		}
		ways = after
	}
	return ways[target+total]
}

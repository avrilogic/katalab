//go:build ignore

package main

func canReach(presets [][]int, goal []int) bool {
	var got [3]bool
	for _, p := range presets {
		if p[0] <= goal[0] && p[1] <= goal[1] && p[2] <= goal[2] {
			for k := range 3 {
				got[k] = got[k] || p[k] == goal[k]
			}
		}
	}
	return got[0] && got[1] && got[2]
}

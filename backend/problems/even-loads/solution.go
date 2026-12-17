//go:build ignore

package main

func evenLoads(crates []int) bool {
	total := 0
	for _, w := range crates {
		total += w
	}
	if total%2 != 0 {
		return false
	}
	half := total / 2
	reach := make([]bool, half+1)
	reach[0] = true
	for _, w := range crates {
		for s := half; s >= w; s-- {
			if reach[s-w] {
				reach[s] = true
			}
		}
	}
	return reach[half]
}

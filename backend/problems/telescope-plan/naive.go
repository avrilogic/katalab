//go:build ignore

package main

func allFit(starts []int, lengths []int) bool {
	for i := range starts {
		for j := i + 1; j < len(starts); j++ {
			if starts[i] < starts[j]+lengths[j] && starts[j] < starts[i]+lengths[i] {
				return false
			}
		}
	}
	return true
}

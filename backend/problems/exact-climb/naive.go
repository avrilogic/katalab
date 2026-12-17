//go:build ignore

package main

func countStretches(changes []int, gain int) int {
	total := 0
	for i := range changes {
		sum := 0
		for _, c := range changes[i:] {
			sum += c
			if sum == gain {
				total++
			}
		}
	}
	return total
}

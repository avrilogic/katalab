//go:build ignore

package main

func countStretches(changes []int, gain int) int {
	seen := map[int]int{0: 1}
	sum, total := 0, 0
	for _, c := range changes {
		sum += c
		total += seen[sum-gain]
		seen[sum]++
	}
	return total
}

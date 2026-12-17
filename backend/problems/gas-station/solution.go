//go:build ignore

package main

func startStation(charge []int, drain []int) int {
	total := 0
	for i := range charge {
		total += charge[i] - drain[i]
	}
	if total < 0 {
		return -1
	}
	start, tank := 0, 0
	for i := range charge {
		tank += charge[i] - drain[i]
		if tank < 0 {
			start, tank = i+1, 0
		}
	}
	return start
}

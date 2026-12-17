//go:build ignore

package main

import "sort"

func convoys(finish int, starts []int, speeds []int) int {
	order := make([]int, len(starts))
	for i := range order {
		order[i] = i
	}
	sort.Slice(order, func(a, b int) bool { return starts[order[a]] > starts[order[b]] })
	count, lead := 0, -1
	for _, i := range order {
		// Later than the convoy in front, compared as fractions.
		if lead < 0 || (finish-starts[i])*speeds[lead] > (finish-starts[lead])*speeds[i] {
			count++
			lead = i
		}
	}
	return count
}

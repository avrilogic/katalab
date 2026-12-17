//go:build ignore

package main

import "sort"

func roomsNeeded(bookings [][]int) int {
	type event struct{ at, change int }
	var events []event
	for _, b := range bookings {
		events = append(events, event{b[0], 1}, event{b[1], -1})
	}
	sort.Slice(events, func(i, j int) bool {
		if events[i].at != events[j].at {
			return events[i].at < events[j].at
		}
		return events[i].change < events[j].change
	})
	best, running := 0, 0
	for _, e := range events {
		running += e.change
		best = max(best, running)
	}
	return best
}

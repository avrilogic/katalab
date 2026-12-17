//go:build ignore

package main

import (
	"cmp"
	"slices"
)

type stop struct{ marker, change int }

func seatsEnough(capacity int, groups []int, boards []int, rides []int) bool {
	events := make([]stop, 0, 2*len(groups))
	for i, people := range groups {
		events = append(events, stop{boards[i], people}, stop{boards[i] + rides[i], -people})
	}
	slices.SortFunc(events, func(a, b stop) int {
		return cmp.Or(cmp.Compare(a.marker, b.marker), cmp.Compare(a.change, b.change))
	})
	load := 0
	for _, e := range events {
		load += e.change
		if load > capacity {
			return false
		}
	}
	return true
}

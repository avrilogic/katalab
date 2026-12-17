//go:build ignore

package main

import (
	"sort"
	"strings"
)

func flightLog(tickets []string) []string {
	sorted := append([]string(nil), tickets...)
	sort.Sort(sort.Reverse(sort.StringSlice(sorted)))
	hops := map[string][]string{}
	for _, t := range sorted {
		a, b, _ := strings.Cut(t, "-")
		hops[a] = append(hops[a], b)
	}
	var route []string
	stack := []string{"HOM"}
	for len(stack) > 0 {
		dock := stack[len(stack)-1]
		if h := hops[dock]; len(h) > 0 {
			hops[dock] = h[:len(h)-1]
			stack = append(stack, h[len(h)-1])
		} else {
			route = append(route, dock)
			stack = stack[:len(stack)-1]
		}
	}
	for i, j := 0, len(route)-1; i < j; i, j = i+1, j-1 {
		route[i], route[j] = route[j], route[i]
	}
	return route
}

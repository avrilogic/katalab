//go:build ignore

package main

import "math"

func cableLength(posts [][]int) int {
	n := len(posts)
	inside := make([]bool, n)
	dist := make([]int, n)
	for i := range dist {
		dist[i] = math.MaxInt
	}
	if n > 0 {
		dist[0] = 0
	}
	abs := func(v int) int {
		if v < 0 {
			return -v
		}
		return v
	}
	total := 0
	for range n {
		u := -1
		for i := range n {
			if !inside[i] && (u < 0 || dist[i] < dist[u]) {
				u = i
			}
		}
		inside[u] = true
		total += dist[u]
		for v := range n {
			if !inside[v] {
				d := abs(posts[v][0]-posts[u][0]) + abs(posts[v][1]-posts[u][1])
				dist[v] = min(dist[v], d)
			}
		}
	}
	return total
}

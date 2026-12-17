//go:build ignore

package main

func spliceCost(ropes []int) int {
	piece := append([]int(nil), ropes...)
	cost := 0
	for len(piece) > 1 {
		a := 0
		for i := range piece {
			if piece[i] < piece[a] {
				a = i
			}
		}
		first := piece[a]
		piece[a] = piece[len(piece)-1]
		piece = piece[:len(piece)-1]
		b := 0
		for i := range piece {
			if piece[i] < piece[b] {
				b = i
			}
		}
		piece[b] += first
		cost += piece[b]
	}
	return cost
}

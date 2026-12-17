//go:build ignore

package main

import "container/heap"

type square struct{ t, y, x int }

type squareHeap []square

func (h squareHeap) Len() int           { return len(h) }
func (h squareHeap) Less(i, j int) bool { return h[i].t < h[j].t }
func (h squareHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *squareHeap) Push(x any)        { *h = append(*h, x.(square)) }
func (h *squareHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func earliestCrossing(flat [][]int) int {
	rows, cols := len(flat), len(flat[0])
	done := make([][]bool, rows)
	for i := range done {
		done[i] = make([]bool, cols)
	}
	h := &squareHeap{{flat[0][0], 0, 0}}
	for h.Len() > 0 {
		s := heap.Pop(h).(square)
		if done[s.y][s.x] {
			continue
		}
		done[s.y][s.x] = true
		if s.y == rows-1 && s.x == cols-1 {
			return s.t
		}
		for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
			y, x := s.y+d[0], s.x+d[1]
			if y >= 0 && y < rows && x >= 0 && x < cols && !done[y][x] {
				heap.Push(h, square{max(s.t, flat[y][x]), y, x})
			}
		}
	}
	return -1
}

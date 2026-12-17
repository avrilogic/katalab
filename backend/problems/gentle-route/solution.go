//go:build ignore

package main

import "container/heap"

type terrace struct{ ramp, y, x int }

type terraceHeap []terrace

func (h terraceHeap) Len() int           { return len(h) }
func (h terraceHeap) Less(i, j int) bool { return h[i].ramp < h[j].ramp }
func (h terraceHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *terraceHeap) Push(x any)        { *h = append(*h, x.(terrace)) }
func (h *terraceHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func leastSteepness(heights [][]int) int {
	rows, cols := len(heights), len(heights[0])
	done := make([][]bool, rows)
	for i := range done {
		done[i] = make([]bool, cols)
	}
	h := &terraceHeap{{0, 0, 0}}
	for h.Len() > 0 {
		t := heap.Pop(h).(terrace)
		if done[t.y][t.x] {
			continue
		}
		done[t.y][t.x] = true
		if t.y == rows-1 && t.x == cols-1 {
			return t.ramp
		}
		for _, d := range [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}} {
			y, x := t.y+d[0], t.x+d[1]
			if y >= 0 && y < rows && x >= 0 && x < cols && !done[y][x] {
				step := heights[y][x] - heights[t.y][t.x]
				if step < 0 {
					step = -step
				}
				heap.Push(h, terrace{max(t.ramp, step), y, x})
			}
		}
	}
	return -1
}

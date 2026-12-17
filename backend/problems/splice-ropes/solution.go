//go:build ignore

package main

import "container/heap"

type minHeap []int

func (h minHeap) Len() int           { return len(h) }
func (h minHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h minHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *minHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *minHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func spliceCost(ropes []int) int {
	h := minHeap(append([]int(nil), ropes...))
	heap.Init(&h)
	cost := 0
	for h.Len() > 1 {
		piece := heap.Pop(&h).(int) + heap.Pop(&h).(int)
		cost += piece
		heap.Push(&h, piece)
	}
	return cost
}

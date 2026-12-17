//go:build ignore

package main

import "container/heap"

// minHeap is the upper half; the lower half is kept with its values negated.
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

func medianTotal(guesses []int) int {
	low, high := &minHeap{}, &minHeap{}
	total := 0
	for _, g := range guesses {
		if low.Len() == 0 || g <= -(*low)[0] {
			heap.Push(low, -g)
		} else {
			heap.Push(high, g)
		}
		if low.Len() > high.Len()+1 {
			heap.Push(high, -heap.Pop(low).(int))
		} else if high.Len() > low.Len() {
			heap.Push(low, -heap.Pop(high).(int))
		}
		total += -(*low)[0]
	}
	return total
}

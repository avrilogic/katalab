//go:build ignore

package main

import "container/heap"

// maxHeap holds the jobs left per filament, the most on top.
type maxHeap []int

func (h maxHeap) Len() int           { return len(h) }
func (h maxHeap) Less(i, j int) bool { return h[i] > h[j] }
func (h maxHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *maxHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *maxHeap) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func fewestSlots(jobs string, gap int) int {
	var count [26]int
	for i := 0; i < len(jobs); i++ {
		count[jobs[i]-'A']++
	}
	h := &maxHeap{}
	for _, c := range count {
		if c > 0 {
			heap.Push(h, c)
		}
	}
	slots := 0
	for h.Len() > 0 {
		var taken []int
		for i := 0; i <= gap && h.Len() > 0; i++ {
			taken = append(taken, heap.Pop(h).(int))
		}
		for _, c := range taken {
			if c > 1 {
				heap.Push(h, c-1)
			}
		}
		if h.Len() > 0 {
			slots += gap + 1
		} else {
			slots += len(taken)
		}
	}
	return slots
}

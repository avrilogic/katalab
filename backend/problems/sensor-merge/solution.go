//go:build ignore

package main

import "container/heap"

// head is the first unused time of a log.
type head struct{ time, log, at int }

type heads []head

func (h heads) Len() int           { return len(h) }
func (h heads) Less(i, j int) bool { return h[i].time < h[j].time }
func (h heads) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *heads) Push(x any)        { *h = append(*h, x.(head)) }
func (h *heads) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func mergeLogs(logs [][]int) []int {
	h := &heads{}
	for r, log := range logs {
		if len(log) > 0 {
			*h = append(*h, head{log[0], r, 0})
		}
	}
	heap.Init(h)
	out := []int{}
	for h.Len() > 0 {
		top := &(*h)[0]
		out = append(out, top.time)
		if top.at+1 < len(logs[top.log]) {
			top.at++
			top.time = logs[top.log][top.at]
			heap.Fix(h, 0)
		} else {
			heap.Pop(h)
		}
	}
	return out
}

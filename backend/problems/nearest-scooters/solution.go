//go:build ignore

package main

import (
	"container/heap"
	"slices"
)

type pick struct{ dist, id int }

// picks is a max-heap: the worst pick is on top.
type picks []pick

func (h picks) Len() int { return len(h) }
func (h picks) Less(i, j int) bool {
	return h[i].dist > h[j].dist || (h[i].dist == h[j].dist && h[i].id > h[j].id)
}
func (h picks) Swap(i, j int) { h[i], h[j] = h[j], h[i] }
func (h *picks) Push(x any)   { *h = append(*h, x.(pick)) }
func (h *picks) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func nearestScooters(xs []int, ys []int, k int) []int {
	h := &picks{}
	for i := range xs {
		heap.Push(h, pick{xs[i]*xs[i] + ys[i]*ys[i], i})
		if h.Len() > k {
			heap.Pop(h)
		}
	}
	out := make([]int, 0, k)
	for _, p := range *h {
		out = append(out, p.id)
	}
	slices.Sort(out)
	return out
}

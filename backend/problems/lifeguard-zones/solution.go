//go:build ignore

package main

import (
	"cmp"
	"container/heap"
	"slices"
)

type zone struct{ start, width int }

// byWidth is a min-heap of zones, the narrowest on top.
type byWidth []zone

func (h byWidth) Len() int           { return len(h) }
func (h byWidth) Less(i, j int) bool { return h[i].width < h[j].width }
func (h byWidth) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *byWidth) Push(x any)        { *h = append(*h, x.(zone)) }
func (h *byWidth) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func narrowestTotal(starts []int, widths []int, swimmers []int) int {
	zones := make([]zone, len(starts))
	for i := range starts {
		zones[i] = zone{starts[i], widths[i]}
	}
	slices.SortFunc(zones, func(a, b zone) int { return cmp.Compare(a.start, b.start) })
	order := slices.Sorted(slices.Values(swimmers))
	h := &byWidth{}
	i, total := 0, 0
	for _, q := range order {
		for ; i < len(zones) && zones[i].start <= q; i++ {
			heap.Push(h, zones[i])
		}
		for h.Len() > 0 && (*h)[0].start+(*h)[0].width-1 < q {
			heap.Pop(h)
		}
		if h.Len() > 0 {
			total += (*h)[0].width
		} else {
			total--
		}
	}
	return total
}

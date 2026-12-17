//go:build ignore

package main

import "container/heap"

type item struct{ t, box int }
type queue []item

func (q queue) Len() int           { return len(q) }
func (q queue) Less(i, j int) bool { return q[i].t < q[j].t }
func (q queue) Swap(i, j int)      { q[i], q[j] = q[j], q[i] }
func (q *queue) Push(x any)        { *q = append(*q, x.(item)) }
func (q *queue) Pop() any {
	old := *q
	x := old[len(old)-1]
	*q = old[:len(old)-1]
	return x
}

func slowestSignal(n int, wires [][]int, start int) int {
	out := make([][][2]int, n)
	for _, w := range wires {
		out[w[0]] = append(out[w[0]], [2]int{w[1], w[2]})
	}
	heard := make([]int, n)
	for i := range heard {
		heard[i] = -1
	}
	q := &queue{{0, start}}
	for q.Len() > 0 {
		it := heap.Pop(q).(item)
		if heard[it.box] >= 0 {
			continue
		}
		heard[it.box] = it.t
		for _, e := range out[it.box] {
			if heard[e[0]] < 0 {
				heap.Push(q, item{it.t + e[1], e[0]})
			}
		}
	}
	slowest := 0
	for _, t := range heard {
		if t < 0 {
			return -1
		}
		slowest = max(slowest, t)
	}
	return slowest
}

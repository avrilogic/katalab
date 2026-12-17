//go:build ignore

package main

func canPlan(n int, needs [][]int) bool {
	open := make([]int, n)
	after := make([][]int, n)
	for _, e := range needs {
		after[e[1]] = append(after[e[1]], e[0])
		open[e[0]]++
	}
	var ready []int
	for i := 0; i < n; i++ {
		if open[i] == 0 {
			ready = append(ready, i)
		}
	}
	taken := 0
	for len(ready) > 0 {
		w := ready[len(ready)-1]
		ready = ready[:len(ready)-1]
		taken++
		for _, next := range after[w] {
			open[next]--
			if open[next] == 0 {
				ready = append(ready, next)
			}
		}
	}
	return taken == n
}

//go:build ignore

package main

func tick(digits []int) []int {
	out := append([]int(nil), digits...)
	for i := len(out) - 1; i >= 0; i-- {
		if out[i] < 9 {
			out[i]++
			return out
		}
		out[i] = 0
	}
	return append([]int{1}, out...)
}

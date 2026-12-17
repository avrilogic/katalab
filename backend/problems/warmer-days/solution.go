//go:build ignore

package main

func daysUntilWarmer(temps []int) []int {
	out := make([]int, len(temps))
	var waiting []int
	for i, t := range temps {
		for len(waiting) > 0 && temps[waiting[len(waiting)-1]] < t {
			j := waiting[len(waiting)-1]
			waiting = waiting[:len(waiting)-1]
			out[j] = i - j
		}
		waiting = append(waiting, i)
	}
	return out
}

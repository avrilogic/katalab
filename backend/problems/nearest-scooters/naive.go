//go:build ignore

package main

func nearestScooters(xs []int, ys []int, k int) []int {
	out := []int{}
	for i := range xs {
		di, closer := xs[i]*xs[i]+ys[i]*ys[i], 0
		for j := range xs {
			dj := xs[j]*xs[j] + ys[j]*ys[j]
			if dj < di || (dj == di && j < i) {
				closer++
			}
		}
		if closer < k {
			out = append(out, i)
		}
	}
	return out
}

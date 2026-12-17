//go:build ignore

package main

func bestStretch(changes []int) int {
	best, cur := changes[0], changes[0]
	for _, v := range changes[1:] {
		cur = max(v, cur+v)
		best = max(best, cur)
	}
	return best
}

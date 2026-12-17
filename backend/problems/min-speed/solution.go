//go:build ignore

package main

func slowestPace(piles []int, hours int) int {
	lo, hi := 1, 1
	for _, p := range piles {
		hi = max(hi, p)
	}
	for lo < hi {
		k := lo + (hi-lo)/2
		needed := 0
		for _, p := range piles {
			needed += (p + k - 1) / k
		}
		if needed <= hours {
			hi = k
		} else {
			lo = k + 1
		}
	}
	return lo
}

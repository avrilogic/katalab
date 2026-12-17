//go:build ignore

package main

func kthFastest(first []int, second []int, k int) int {
	lo, hi := max(0, k-len(second)), min(k, len(first))
	for lo < hi {
		i := lo + (hi-lo)/2
		if first[i] < second[k-i-1] {
			lo = i + 1
		} else {
			hi = i
		}
	}
	i, j := lo, k-lo
	switch {
	case i == 0:
		return second[j-1]
	case j == 0:
		return first[i-1]
	}
	return max(first[i-1], second[j-1])
}

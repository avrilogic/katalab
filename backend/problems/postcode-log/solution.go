//go:build ignore

package main

func distinctCodes(codes []int) []int {
	k := 0
	for _, c := range codes {
		if k == 0 || c != codes[k-1] {
			codes[k] = c
			k++
		}
	}
	return codes[:k]
}

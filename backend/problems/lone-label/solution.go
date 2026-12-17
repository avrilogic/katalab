//go:build ignore

package main

func loneLabel(codes []int) int {
	ones, twos := 0, 0
	for _, c := range codes {
		ones = (ones ^ c) &^ twos
		twos = (twos ^ c) &^ ones
	}
	return ones
}

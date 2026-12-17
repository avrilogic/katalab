//go:build ignore

package main

import "math"

func cheapestTrip(n int, flights [][]int, origin int, target int, stops int) int {
	price := make([]int, n)
	for i := range price {
		price[i] = math.MaxInt
	}
	price[origin] = 0
	for round := 0; round <= stops; round++ {
		next := append([]int(nil), price...)
		for _, f := range flights {
			if price[f[0]] != math.MaxInt && price[f[0]]+f[2] < next[f[1]] {
				next[f[1]] = price[f[0]] + f[2]
			}
		}
		price = next
	}
	if price[target] == math.MaxInt {
		return -1
	}
	return price[target]
}

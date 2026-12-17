//go:build ignore

package main

import "math"

func reverseDigits(x int) int {
	rest, result := x, 0
	if x < 0 {
		rest = -x
	}
	for rest > 0 {
		result = result*10 + rest%10
		rest /= 10
	}
	if x < 0 {
		result = -result
	}
	if result < math.MinInt32 || result > math.MaxInt32 {
		return 0
	}
	return result
}

//go:build ignore

package main

func cheapestClimb(tolls []int) int {
	a, b := 0, 0
	for _, t := range tolls {
		a, b = b, min(a, b)+t
	}
	return min(a, b)
}

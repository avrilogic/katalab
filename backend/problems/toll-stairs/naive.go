//go:build ignore

package main

import "math"

func cheapestClimb(tolls []int) int {
	n, best := len(tolls), math.MaxInt
	type spot struct{ at, paid int }
	stack := []spot{{-1, 0}}
	for len(stack) > 0 {
		s := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		for step := s.at + 1; step <= s.at+2; step++ {
			if step >= n {
				best = min(best, s.paid)
			} else {
				stack = append(stack, spot{step, s.paid + tolls[step]})
			}
		}
	}
	return best
}

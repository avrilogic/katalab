//go:build ignore

package main

func stairWays(steps int) int {
	here, ahead := 1, 1
	for i := 0; i < steps; i++ {
		here, ahead = ahead, here+ahead
	}
	return here
}

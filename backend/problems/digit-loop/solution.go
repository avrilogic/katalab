//go:build ignore

package main

func step(x int) int {
	s := 0
	for ; x > 0; x /= 10 {
		s += (x % 10) * (x % 10)
	}
	return s
}

func settles(n int) bool {
	slow, fast := n, step(n)
	for fast != 1 && slow != fast {
		slow, fast = step(slow), step(step(fast))
	}
	return fast == 1
}

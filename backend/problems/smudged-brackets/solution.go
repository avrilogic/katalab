//go:build ignore

package main

func couldBalance(line string) bool {
	low, high := 0, 0
	for _, ch := range line {
		switch ch {
		case '(':
			low, high = low+1, high+1
		case ')':
			low, high = low-1, high-1
		default:
			low, high = low-1, high+1
		}
		if high < 0 {
			return false
		}
		low = max(low, 0)
	}
	return low == 0
}

//go:build ignore

package main

func missingTicket(tickets []int) int {
	x := len(tickets)
	for i, t := range tickets {
		x ^= i ^ t
	}
	return x
}

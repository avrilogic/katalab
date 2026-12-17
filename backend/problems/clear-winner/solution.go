//go:build ignore

package main

func clearWinner(ballots []int) int {
	candidate, lead := -1, 0
	for _, b := range ballots {
		if lead == 0 {
			candidate = b
		}
		if b == candidate {
			lead++
		} else {
			lead--
		}
	}
	votes := 0
	for _, b := range ballots {
		if b == candidate {
			votes++
		}
	}
	if 2*votes > len(ballots) {
		return candidate
	}
	return -1
}

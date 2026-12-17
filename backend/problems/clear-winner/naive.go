//go:build ignore

package main

func clearWinner(ballots []int) int {
	for _, b := range ballots {
		votes := 0
		for _, other := range ballots {
			if other == b {
				votes++
			}
		}
		if 2*votes > len(ballots) {
			return b
		}
	}
	return -1
}

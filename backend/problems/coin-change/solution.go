//go:build ignore

package main

func fewestCoins(coins []int, amount int) int {
	none := amount + 1
	fewest := make([]int, amount+1)
	for a := 1; a <= amount; a++ {
		fewest[a] = none
		for _, c := range coins {
			if c <= a && fewest[a-c]+1 < fewest[a] {
				fewest[a] = fewest[a-c] + 1
			}
		}
	}
	if fewest[amount] == none {
		return -1
	}
	return fewest[amount]
}

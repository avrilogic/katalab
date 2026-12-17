//go:build ignore

package main

func sortedPair(prices []int, budget int) []int {
	i, j := 0, len(prices)-1
	for i < j {
		total := prices[i] + prices[j]
		switch {
		case total == budget:
			return []int{i, j}
		case total < budget:
			i++
		default:
			j--
		}
	}
	return []int{}
}

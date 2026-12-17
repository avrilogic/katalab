//go:build ignore

package main

func mirrorCuts(ribbon string) int {
	mirrored := func(i, j int) bool {
		for ; i < j; i, j = i+1, j-1 {
			if ribbon[i] != ribbon[j] {
				return false
			}
		}
		return true
	}
	var ways func(i int) int
	ways = func(i int) int {
		if i == len(ribbon) {
			return 1
		}
		total := 0
		for j := i; j < len(ribbon); j++ {
			if mirrored(i, j) {
				total += ways(j + 1)
			}
		}
		return total
	}
	return ways(0)
}

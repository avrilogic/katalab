//go:build ignore

package main

func hasRepeat(badges []int) bool {
	for i := range badges {
		for j := i + 1; j < len(badges); j++ {
			if badges[i] == badges[j] {
				return true
			}
		}
	}
	return false
}

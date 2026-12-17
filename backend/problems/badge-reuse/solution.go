//go:build ignore

package main

func hasRepeat(badges []int) bool {
	seen := map[int]bool{}
	for _, b := range badges {
		if seen[b] {
			return true
		}
		seen[b] = true
	}
	return false
}

//go:build ignore

package main

func countBlends(labels []string) int {
	blends := map[[26]int]bool{}
	for _, label := range labels {
		var key [26]int
		for _, r := range label {
			key[r-'a']++
		}
		blends[key] = true
	}
	return len(blends)
}

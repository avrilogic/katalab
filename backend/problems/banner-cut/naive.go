//go:build ignore

package main

func shortestCut(banner string, word string) string {
	var need [26]int
	for i := 0; i < len(word); i++ {
		need[word[i]-'a']++
	}
	best, found := "", false
	for start := 0; start < len(banner); start++ {
		var have [26]int
		for end := start; end < len(banner); end++ {
			have[banner[end]-'a']++
			covered := true
			for i := range have {
				if have[i] < need[i] {
					covered = false
				}
			}
			if covered {
				if !found || end-start+1 < len(best) {
					best, found = banner[start:end+1], true
				}
				break
			}
		}
	}
	return best
}

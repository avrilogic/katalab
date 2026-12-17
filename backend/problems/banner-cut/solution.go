//go:build ignore

package main

func shortestCut(banner string, word string) string {
	var need [26]int
	for i := 0; i < len(word); i++ {
		need[word[i]-'a']++
	}
	missing := len(word)
	bestStart, bestLen := 0, len(banner)+1
	start := 0
	for end := 0; end < len(banner); end++ {
		c := banner[end] - 'a'
		if need[c] > 0 {
			missing--
		}
		need[c]--
		for missing == 0 {
			if end-start+1 < bestLen {
				bestStart, bestLen = start, end-start+1
			}
			d := banner[start] - 'a'
			need[d]++
			if need[d] > 0 {
				missing++
			}
			start++
		}
	}
	if bestLen > len(banner) {
		return ""
	}
	return banner[bestStart : bestStart+bestLen]
}

//go:build ignore

package main

func countKeepings(banner string, word string) int {
	const mod = 1_000_000_007
	ways := make([]int, len(word)+1)
	ways[0] = 1
	for i := 0; i < len(banner); i++ {
		for j := len(word); j > 0; j-- {
			if word[j-1] == banner[i] {
				ways[j] = (ways[j] + ways[j-1]) % mod
			}
		}
	}
	return ways[len(word)]
}

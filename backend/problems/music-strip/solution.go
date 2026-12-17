//go:build ignore

package main

func countSnippets(strip string) int {
	next := [][26]int32{{}} // suffix trie; 0 is the root
	for i := range len(strip) {
		node := int32(0)
		for j := i; j < len(strip); j++ {
			c := strip[j] - 'a'
			if next[node][c] == 0 {
				next[node][c] = int32(len(next))
				next = append(next, [26]int32{})
			}
			node = next[node][c]
		}
	}
	return len(next) - 1
}

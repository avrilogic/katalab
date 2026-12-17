//go:build ignore

package main

func foundWords(grid []string, words []string) []int {
	next := [][26]int{{}} // trie; 0 is the root and means "no child"
	ends := make([]int, len(words))
	for i, w := range words {
		n := 0
		for j := 0; j < len(w); j++ {
			c := w[j] - 'a'
			if next[n][c] == 0 {
				next[n][c] = len(next)
				next = append(next, [26]int{})
			}
			n = next[n][c]
		}
		ends[i] = n
	}
	reached := make([]bool, len(next)) // the prefix of this node occurs in the grid
	cells := make([][]byte, len(grid))
	for r, row := range grid {
		cells[r] = []byte(row)
	}
	var walk func(r, c, node int)
	walk = func(r, c, node int) {
		if r < 0 || r >= len(cells) || c < 0 || c >= len(cells[r]) || cells[r][c] == '#' {
			return
		}
		letter := cells[r][c]
		child := next[node][letter-'a']
		if child == 0 {
			return
		}
		reached[child] = true
		cells[r][c] = '#' // on the current path
		walk(r+1, c, child)
		walk(r-1, c, child)
		walk(r, c+1, child)
		walk(r, c-1, child)
		cells[r][c] = letter
	}
	for r := range cells {
		for c := range cells[r] {
			walk(r, c, 0)
		}
	}
	out := []int{}
	for i, e := range ends {
		if e != 0 && reached[e] {
			out = append(out, i)
		}
	}
	return out
}

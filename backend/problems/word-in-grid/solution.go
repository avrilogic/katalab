//go:build ignore

package main

func hiddenWord(board []string, word string) bool {
	if word == "" {
		return true
	}
	used := map[[2]int]bool{}
	var trace func(r, c, i int) bool
	trace = func(r, c, i int) bool {
		if i == len(word) {
			return true
		}
		if r < 0 || r >= len(board) || c < 0 || c >= len(board[r]) || used[[2]int{r, c}] || board[r][c] != word[i] {
			return false
		}
		used[[2]int{r, c}] = true
		found := trace(r+1, c, i+1) || trace(r-1, c, i+1) || trace(r, c+1, i+1) || trace(r, c-1, i+1)
		used[[2]int{r, c}] = false
		return found
	}
	for r := range board {
		for c := range board[r] {
			if trace(r, c, 0) {
				return true
			}
		}
	}
	return false
}

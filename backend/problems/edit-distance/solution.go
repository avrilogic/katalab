//go:build ignore

package main

func typoDistance(typed string, meant string) int {
	row := make([]int, len(meant)+1)
	for j := range row {
		row[j] = j
	}
	for i := 1; i <= len(typed); i++ {
		diagonal := row[0]
		row[0] = i
		for j := 1; j <= len(meant); j++ {
			above := row[j]
			if typed[i-1] == meant[j-1] {
				row[j] = diagonal
			} else {
				row[j] = 1 + min(diagonal, above, row[j-1])
			}
			diagonal = above
		}
	}
	return row[len(meant)]
}

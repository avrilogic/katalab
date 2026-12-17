//go:build ignore

package main

func sharedNotes(first string, second string) int {
	prev := make([]int, len(second)+1)
	for i := 0; i < len(first); i++ {
		row := make([]int, len(second)+1)
		for j := 0; j < len(second); j++ {
			if first[i] == second[j] {
				row[j+1] = prev[j] + 1
			} else {
				row[j+1] = max(prev[j+1], row[j])
			}
		}
		prev = row
	}
	return prev[len(second)]
}

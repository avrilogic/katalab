//go:build ignore

package main

func peacefulBoards(n int) int {
	var place func(row int, cols, down, up uint) int
	place = func(row int, cols, down, up uint) int {
		if row == n {
			return 1
		}
		total := 0
		free := ^(cols | down | up) & (1<<uint(n) - 1)
		for free != 0 {
			bit := free & -free
			free -= bit
			total += place(row+1, cols|bit, (down|bit)<<1, (up|bit)>>1)
		}
		return total
	}
	return place(0, 0, 0, 0)
}

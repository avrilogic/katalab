//go:build ignore

package main

func tourOrder(cases [][]int) []int {
	out := []int{}
	if len(cases) == 0 {
		return out
	}
	top, bottom, left, right := 0, len(cases)-1, 0, len(cases[0])-1
	for top <= bottom && left <= right {
		for c := left; c <= right; c++ {
			out = append(out, cases[top][c])
		}
		top++
		for r := top; r <= bottom; r++ {
			out = append(out, cases[r][right])
		}
		right--
		if top <= bottom {
			for c := right; c >= left; c-- {
				out = append(out, cases[bottom][c])
			}
			bottom--
		}
		if left <= right {
			for r := bottom; r >= top; r-- {
				out = append(out, cases[r][left])
			}
			left++
		}
	}
	return out
}

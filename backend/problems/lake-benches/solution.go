//go:build ignore

package main

func row(vals []int) int {
	take, skip := 0, 0
	for _, v := range vals {
		take, skip = skip+v, max(take, skip)
	}
	return max(take, skip)
}

func bestCircle(visitors []int) int {
	switch n := len(visitors); n {
	case 0:
		return 0
	case 1:
		return visitors[0]
	default:
		return max(row(visitors[1:]), row(visitors[:n-1]))
	}
}

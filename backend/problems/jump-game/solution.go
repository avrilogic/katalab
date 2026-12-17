//go:build ignore

package main

func canCross(stones []int) bool {
	far := 0
	for i, s := range stones {
		if i > far {
			return false
		}
		far = max(far, i+s)
	}
	return true
}

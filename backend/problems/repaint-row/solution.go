//go:build ignore

package main

func longestRepaint(fence string, k int) int {
	var count [26]int
	start, top := 0, 0
	for end := 0; end < len(fence); end++ {
		c := fence[end] - 'A'
		count[c]++
		top = max(top, count[c])
		if end-start+1-top > k {
			count[fence[start]-'A']--
			start++
		}
	}
	return len(fence) - start
}

//go:build ignore

package main

func isMix(first string, second string, heard string) bool {
	n, m := len(first), len(second)
	if n+m != len(heard) {
		return false
	}
	ok := make([]bool, m+1)
	for i := 0; i <= n; i++ {
		for j := 0; j <= m; j++ {
			if i == 0 && j == 0 {
				ok[j] = true
				continue
			}
			c := heard[i+j-1]
			ok[j] = (i > 0 && ok[j] && first[i-1] == c) || (j > 0 && ok[j-1] && second[j-1] == c)
		}
	}
	return ok[m]
}

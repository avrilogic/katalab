//go:build ignore

package main

func matches(code string, pattern string) bool {
	n, m := len(code), len(pattern)
	ok := make([][]bool, n+1)
	for i := range ok {
		ok[i] = make([]bool, m+1)
	}
	ok[n][m] = true
	for i := n; i >= 0; i-- {
		for j := m - 1; j >= 0; j-- {
			first := i < n && (pattern[j] == code[i] || pattern[j] == '.')
			if j+1 < m && pattern[j+1] == '*' {
				ok[i][j] = ok[i][j+2] || (first && ok[i+1][j])
			} else {
				ok[i][j] = first && ok[i+1][j+1]
			}
		}
	}
	return ok[0][0]
}

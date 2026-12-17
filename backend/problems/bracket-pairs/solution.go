//go:build ignore

package main

func nestedStrings(n int) []string {
	var out []string
	chars := make([]byte, 0, 2*n)
	var extend func(opened, closed int)
	extend = func(opened, closed int) {
		if closed == n {
			out = append(out, string(chars))
			return
		}
		if opened < n {
			chars = append(chars, '(')
			extend(opened+1, closed)
			chars = chars[:len(chars)-1]
		}
		if closed < opened {
			chars = append(chars, ')')
			extend(opened, closed+1)
			chars = chars[:len(chars)-1]
		}
	}
	extend(0, 0)
	return out
}

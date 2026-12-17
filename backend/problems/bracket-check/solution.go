//go:build ignore

package main

func balanced(code string) bool {
	partner := map[rune]rune{')': '(', ']': '[', '}': '{'}
	var stack []rune
	for _, c := range code {
		switch c {
		case '(', '[', '{':
			stack = append(stack, c)
		case ')', ']', '}':
			if len(stack) == 0 || stack[len(stack)-1] != partner[c] {
				return false
			}
			stack = stack[:len(stack)-1]
		}
	}
	return len(stack) == 0
}

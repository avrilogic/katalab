//go:build ignore

package main

func countReadings(digits string) int {
	count := 0
	stack := []int{0}
	for len(stack) > 0 {
		i := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if i == len(digits) {
			count = (count + 1) % 1_000_000_007
		} else if digits[i] != '0' {
			stack = append(stack, i+1)
			if i+1 < len(digits) {
				if pair := int(digits[i]-'0')*10 + int(digits[i+1]-'0'); pair >= 10 && pair <= 32 {
					stack = append(stack, i+2)
				}
			}
		}
	}
	return count
}

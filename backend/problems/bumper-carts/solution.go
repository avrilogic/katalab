//go:build ignore

package main

func remainingCarts(carts []int) []int {
	stack := []int{}
	for _, c := range carts {
		alive := true
		for alive && c < 0 && len(stack) > 0 && stack[len(stack)-1] > 0 {
			east := stack[len(stack)-1]
			if east <= -c {
				stack = stack[:len(stack)-1]
			}
			if east >= -c {
				alive = false
			}
		}
		if alive {
			stack = append(stack, c)
		}
	}
	return stack
}

//go:build ignore

package main

func allOrders(letters string) []string {
	rest := []byte(letters)
	var out []string
	var place func(depth int)
	place = func(depth int) {
		if depth == len(rest) {
			out = append(out, string(rest))
			return
		}
		for i := depth; i < len(rest); i++ {
			rest[depth], rest[i] = rest[i], rest[depth]
			place(depth + 1)
			rest[depth], rest[i] = rest[i], rest[depth]
		}
	}
	place(0)
	return out
}

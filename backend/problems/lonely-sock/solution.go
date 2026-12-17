//go:build ignore

package main

func lonelySock(socks []int) int {
	x := 0
	for _, s := range socks {
		x ^= s
	}
	return x
}

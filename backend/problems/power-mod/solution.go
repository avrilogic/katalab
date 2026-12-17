//go:build ignore

package main

func powerMod(base int, exponent int, modulus int) int {
	result, b, e := 1%modulus, base%modulus, exponent
	for e > 0 {
		if e&1 == 1 {
			result = result * b % modulus
		}
		b = b * b % modulus
		e >>= 1
	}
	return result
}

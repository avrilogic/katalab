//go:build ignore

package main

func countReadings(digits string) int {
	const mod = 1_000_000_007
	prev, cur := 1, 1
	for i := 0; i < len(digits); i++ {
		ways := 0
		if digits[i] != '0' {
			ways = cur
		}
		if i > 0 {
			if pair := int(digits[i-1]-'0')*10 + int(digits[i]-'0'); pair >= 10 && pair <= 32 {
				ways += prev
			}
		}
		prev, cur = cur, ways%mod
	}
	return cur
}

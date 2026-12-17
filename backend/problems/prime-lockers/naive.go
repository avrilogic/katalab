//go:build ignore

package main

func primeLockers(n int) int {
	count := 0
	for k := 2; k < n; k++ {
		d := 2
		for d*d <= k && k%d != 0 {
			d++
		}
		if d*d > k {
			count++
		}
	}
	return count
}

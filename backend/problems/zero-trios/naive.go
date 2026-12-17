//go:build ignore

package main

import "slices"

func neutralTrios(charges []int) int {
	c := slices.Clone(charges)
	slices.Sort(c)
	n, count := len(c), 0
	for i := 0; i < n; i++ {
		if i > 0 && c[i] == c[i-1] {
			continue
		}
		for j := i + 1; j < n; j++ {
			if j > i+1 && c[j] == c[j-1] {
				continue
			}
			for k := j + 1; k < n; k++ {
				if k > j+1 && c[k] == c[k-1] {
					continue
				}
				if c[i]+c[j]+c[k] == 0 {
					count++
				}
			}
		}
	}
	return count
}

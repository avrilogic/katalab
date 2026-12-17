//go:build ignore

package main

import "slices"

func neutralTrios(charges []int) int {
	c := slices.Clone(charges)
	slices.Sort(c)
	count := 0
	for i := 0; i+2 < len(c); i++ {
		if i > 0 && c[i] == c[i-1] {
			continue
		}
		lo, hi := i+1, len(c)-1
		for lo < hi {
			switch sum := c[i] + c[lo] + c[hi]; {
			case sum < 0:
				lo++
			case sum > 0:
				hi--
			default:
				count++
				lo++
				for lo < hi && c[lo] == c[lo-1] {
					lo++
				}
				hi--
			}
		}
	}
	return count
}

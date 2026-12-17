//go:build ignore

package main

import "sort"

func allInRuns(tiles []int, w int) bool {
	if len(tiles)%w != 0 {
		return false
	}
	sorted := append([]int(nil), tiles...)
	sort.Ints(sorted)
	var nums, left []int
	for _, v := range sorted {
		if n := len(nums); n > 0 && nums[n-1] == v {
			left[n-1]++
		} else {
			nums = append(nums, v)
			left = append(left, 1)
		}
	}
	for i, v := range nums {
		k := left[i]
		if k == 0 {
			continue
		}
		for d := 1; d < w; d++ {
			j := i + d
			if j >= len(nums) || nums[j] != v+d || left[j] < k {
				return false
			}
			left[j] -= k
		}
	}
	return true
}

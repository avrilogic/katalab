//go:build ignore

package main

import "sort"

func mostRequested(requests []int, k int) []int {
	count := map[int]int{}
	for _, r := range requests {
		count[r]++
	}
	songs := make([]int, 0, len(count))
	for s := range count {
		songs = append(songs, s)
	}
	sort.Slice(songs, func(i, j int) bool { return count[songs[i]] > count[songs[j]] })
	return songs[:k]
}

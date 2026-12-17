//go:build ignore

package main

import "sort"

func sortedBytes(s string) string {
	b := []byte(s)
	sort.Slice(b, func(i, j int) bool { return b[i] < b[j] })
	return string(b)
}

func hidesShuffle(word string, message string) bool {
	target := sortedBytes(word)
	for i := 0; i+len(word) <= len(message); i++ {
		if sortedBytes(message[i:i+len(word)]) == target {
			return true
		}
	}
	return false
}

//go:build ignore

package main

func hidesShuffle(word string, message string) bool {
	m := len(word)
	if m > len(message) {
		return false
	}
	var need, have [26]int
	for i := 0; i < m; i++ {
		need[word[i]-'a']++
	}
	for i := 0; i < len(message); i++ {
		have[message[i]-'a']++
		if i >= m {
			have[message[i-m]-'a']--
		}
		if i >= m-1 && have == need {
			return true
		}
	}
	return false
}

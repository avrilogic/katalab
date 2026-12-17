//go:build ignore

package main

func isRearrangement(written string, printed string) bool {
	var count [26]int
	for i := 0; i < len(written); i++ {
		count[written[i]-'a']++
	}
	for i := 0; i < len(printed); i++ {
		count[printed[i]-'a']--
	}
	return count == [26]int{}
}

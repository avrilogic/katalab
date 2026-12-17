//go:build ignore

package main

var pagerLetters = [10]string{"", "ae", "bcd", "fgh", "io", "jkl", "mn", "pqr", "stu", "vwxyz"}

func pagerWords(digits string) []string {
	if digits == "" {
		return []string{}
	}
	var out []string
	word := make([]byte, 0, len(digits))
	var spell func(i int)
	spell = func(i int) {
		if i == len(digits) {
			out = append(out, string(word))
			return
		}
		for _, ch := range []byte(pagerLetters[digits[i]-'0']) {
			word = append(word, ch)
			spell(i + 1)
			word = word[:len(word)-1]
		}
	}
	spell(0)
	return out
}

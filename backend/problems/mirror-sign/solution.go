//go:build ignore

package main

func counts(c byte) bool {
	return c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9'
}

func lower(c byte) byte {
	if c >= 'A' && c <= 'Z' {
		return c + 'a' - 'A'
	}
	return c
}

func isMirror(text string) bool {
	i, j := 0, len(text)-1
	for i < j {
		switch {
		case !counts(text[i]):
			i++
		case !counts(text[j]):
			j--
		case lower(text[i]) != lower(text[j]):
			return false
		default:
			i++
			j--
		}
	}
	return true
}

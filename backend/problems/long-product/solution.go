//go:build ignore

package main

import "strings"

func paperMultiply(a string, b string) string {
	digits := make([]int, len(a)+len(b))
	for i := len(a) - 1; i >= 0; i-- {
		for j := len(b) - 1; j >= 0; j-- {
			total := digits[i+j+1] + int(a[i]-'0')*int(b[j]-'0')
			digits[i+j+1] = total % 10
			digits[i+j] += total / 10
		}
	}
	var text strings.Builder
	for _, d := range digits {
		if text.Len() > 0 || d != 0 {
			text.WriteByte(byte('0' + d))
		}
	}
	if text.Len() == 0 {
		return "0"
	}
	return text.String()
}

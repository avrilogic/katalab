//go:build ignore

package main

func sharedPrefix(words []string) string {
	if len(words) == 0 {
		return ""
	}
	p := words[0]
	for _, w := range words[1:] {
		i := 0
		for i < len(p) && i < len(w) && p[i] == w[i] {
			i++
		}
		p = p[:i]
	}
	return p
}

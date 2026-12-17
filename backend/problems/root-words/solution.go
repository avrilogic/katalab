//go:build ignore

package main

import "strings"

type stemNode struct {
	end  bool
	next [26]*stemNode
}

func shorten(stems []string, sentence string) string {
	root := &stemNode{}
	for _, s := range stems {
		n := root
		for i := 0; i < len(s); i++ {
			c := s[i] - 'a'
			if n.next[c] == nil {
				n.next[c] = &stemNode{}
			}
			n = n.next[c]
		}
		n.end = true
	}
	words := strings.Split(sentence, " ")
	for k, w := range words {
		n := root
		for i := 0; i < len(w); i++ {
			n = n.next[w[i]-'a']
			if n == nil {
				break
			}
			if n.end {
				words[k] = w[:i+1]
				break
			}
		}
	}
	return strings.Join(words, " ")
}

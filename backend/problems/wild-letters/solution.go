//go:build ignore

package main

type node struct {
	end  bool
	next [26]*node
}

func (n *node) fits(p string) bool {
	if n == nil {
		return false
	}
	if p == "" {
		return n.end
	}
	if p[0] != '.' {
		return n.next[p[0]-'a'].fits(p[1:])
	}
	for _, c := range n.next {
		if c.fits(p[1:]) {
			return true
		}
	}
	return false
}

func patternHits(words []string, patterns []string) []int {
	root := &node{}
	for _, w := range words {
		n := root
		for i := 0; i < len(w); i++ {
			c := w[i] - 'a'
			if n.next[c] == nil {
				n.next[c] = &node{}
			}
			n = n.next[c]
		}
		n.end = true
	}
	out := make([]int, len(patterns))
	for i, p := range patterns {
		if root.fits(p) {
			out[i] = 1
		}
	}
	return out
}

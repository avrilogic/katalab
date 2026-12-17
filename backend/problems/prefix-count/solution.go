//go:build ignore

package main

type node struct {
	count int
	next  [26]*node
}

func countPrefixes(words []string, prefixes []string) []int {
	root := &node{}
	for _, w := range words {
		n := root
		for i := 0; i < len(w); i++ {
			c := w[i] - 'a'
			if n.next[c] == nil {
				n.next[c] = &node{}
			}
			n = n.next[c]
			n.count++
		}
	}
	out := make([]int, 0, len(prefixes))
	for _, p := range prefixes {
		if p == "" {
			out = append(out, len(words))
			continue
		}
		n := root
		for i := 0; i < len(p) && n != nil; i++ {
			n = n.next[p[i]-'a']
		}
		if n == nil {
			out = append(out, 0)
		} else {
			out = append(out, n.count)
		}
	}
	return out
}

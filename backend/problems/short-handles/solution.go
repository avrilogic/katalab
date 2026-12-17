//go:build ignore

package main

type node struct {
	count int
	next  [26]*node
}

func mentionLengths(names []string) []int {
	root := &node{}
	for _, name := range names {
		n := root
		for i := 0; i < len(name); i++ {
			c := name[i] - 'a'
			if n.next[c] == nil {
				n.next[c] = &node{}
			}
			n = n.next[c]
			n.count++
		}
	}
	out := make([]int, len(names))
	for k, name := range names {
		n := root
		for i := 0; i < len(name); i++ {
			n = n.next[name[i]-'a']
			out[k] = i + 1
			if n.count == 1 {
				break
			}
		}
	}
	return out
}

//go:build ignore

package main

const bits = 40

func widestXor(seeds []int) int {
	next := make([][2]int32, 1, len(seeds)*bits+1) // 0 is the root and means "none"
	best := 0
	for i, s := range seeds {
		if i > 0 {
			node, got := int32(0), 0
			for bit := bits - 1; bit >= 0; bit-- {
				want := (s>>bit)&1 ^ 1
				if next[node][want] != 0 {
					got |= 1 << bit
					node = next[node][want]
				} else {
					node = next[node][want^1]
				}
			}
			best = max(best, got)
		}
		node := int32(0)
		for bit := bits - 1; bit >= 0; bit-- {
			b := (s >> bit) & 1
			if next[node][b] == 0 {
				next[node][b] = int32(len(next))
				next = append(next, [2]int32{})
			}
			node = next[node][b]
		}
	}
	return best
}

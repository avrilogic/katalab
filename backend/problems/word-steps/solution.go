//go:build ignore

package main

func fewestMoves(start string, goal string, words []string) int {
	if start == goal {
		return 0
	}
	left := make(map[string]bool, len(words))
	for _, w := range words {
		left[w] = true
	}
	if !left[goal] {
		return -1
	}
	delete(left, start)
	level, moves := []string{start}, 0
	for len(level) > 0 {
		moves++
		var following []string
		for _, word := range level {
			step := []byte(word)
			for i := range step {
				orig := step[i]
				for ch := byte('a'); ch <= 'z'; ch++ {
					step[i] = ch
					s := string(step)
					if left[s] {
						if s == goal {
							return moves
						}
						delete(left, s)
						following = append(following, s)
					}
				}
				step[i] = orig
			}
		}
		level = following
	}
	return -1
}

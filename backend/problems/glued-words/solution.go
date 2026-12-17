//go:build ignore

package main

func canSplit(tape string, words []string) bool {
	known := map[string]bool{}
	longest := 0
	for _, w := range words {
		known[w] = true
		longest = max(longest, len(w))
	}
	ok := make([]bool, len(tape)+1)
	ok[0] = true
	for end := 1; end <= len(tape); end++ {
		for start := max(0, end-longest); start < end && !ok[end]; start++ {
			ok[end] = ok[start] && known[tape[start:end]]
		}
	}
	return ok[len(tape)]
}

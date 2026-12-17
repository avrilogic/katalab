//go:build ignore

package main

func letterOrder(words []string) string {
	var used [26]bool
	var edge [26][26]bool
	var before [26]int
	for _, w := range words {
		for i := 0; i < len(w); i++ {
			used[w[i]-'a'] = true
		}
	}
	for i := 1; i < len(words); i++ {
		a, b := words[i-1], words[i]
		k := 0
		for k < len(a) && k < len(b) && a[k] == b[k] {
			k++
		}
		if k == len(a) || k == len(b) {
			if len(a) > len(b) {
				return ""
			}
			continue
		}
		x, y := a[k]-'a', b[k]-'a'
		if !edge[x][y] {
			edge[x][y] = true
			before[y]++
		}
	}
	total := 0
	for _, u := range used {
		if u {
			total++
		}
	}
	var out []byte
	for {
		c := -1
		for i := 0; i < 26 && c < 0; i++ {
			if used[i] && before[i] == 0 {
				c = i
			}
		}
		if c < 0 {
			break
		}
		used[c] = false
		out = append(out, byte('a'+c))
		for d := 0; d < 26; d++ {
			if edge[c][d] {
				before[d]--
			}
		}
	}
	if len(out) != total {
		return ""
	}
	return string(out)
}

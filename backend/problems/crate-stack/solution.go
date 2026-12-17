//go:build ignore

package main

func stackLog(ops []string, weights []int) []int {
	lightest, out := []int{}, []int{}
	for i, op := range ops {
		switch op {
		case "push":
			w := weights[i]
			if len(lightest) > 0 {
				w = min(w, lightest[len(lightest)-1])
			}
			lightest = append(lightest, w)
		case "pop":
			lightest = lightest[:len(lightest)-1]
		default:
			out = append(out, lightest[len(lightest)-1])
		}
	}
	return out
}

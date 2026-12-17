package run

// Compose and Read are the harness, for the tests outside the package.
func Compose(language, source string, p Problem, cases []int, marker string) (string, map[string]string, error) {
	h, err := compose(language, source, p, cases, marker)
	return h.source, h.files, err
}

// Read is read.
func Read(output, marker string) (map[int]string, string) {
	r := read(output, marker)
	out := map[int]string{}
	for k, v := range r.results {
		out[k] = string(v)
	}
	return out, r.printed
}

// Same is same.
var Same = same

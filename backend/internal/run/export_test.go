package run

// Read is read, for the tests outside the package.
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

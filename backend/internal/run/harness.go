package run

import (
	"bytes"
	"encoding/json"
	"slices"
	"strconv"
	"strings"
)

// Problem is how a problem of the algorithms course is checked (spec 009):
// one function, called by a harness for every case.
type Problem struct {
	// Function in snake_case; Go gets it in camelCase.
	Function string
	Params   []Param
	Result   Param
	// AnyOrder: a list result may come in any order.
	AnyOrder bool
	Cases    []Case
	// LimitsMs is the time a large case may take, per language, measured
	// from the reference (FR-010); Complexity is what the problem expects.
	LimitsMs   map[string]int
	Complexity string
}

// Param is an argument or the result: its name and one of the types int,
// bool, string, int[], string[], int[][], list, tree.
type Param struct{ Name, Type string }

// Case is one test, as JSON. A large case has Generate instead of Args.
type Case struct {
	Args              []json.RawMessage
	Expected          json.RawMessage
	Example, Showable bool
	// Generate makes the arguments in the program from a fixed seed, so that
	// megabytes of input never travel (FR-003); one per parameter.
	Generate []Gen
	// Size names how large it is, for "too slow": "n = 100,000".
	Size string
}

// Gen is one argument of a large case: a plain value, or ints or a text
// made by splitmix64 from a seed.
type Gen struct {
	Value json.RawMessage
	// Ints and Text are the length; Min and Max bound the ints, Alphabet
	// gives the letters of the text.
	Ints, Text int
	Min, Max   int64
	Alphabet   string
	Seed       uint64
}

// value is a JSON value read with numbers kept as text.
func value(raw json.RawMessage) (any, error) {
	d := json.NewDecoder(bytes.NewReader(raw))
	d.UseNumber()
	var v any
	err := d.Decode(&v)
	return v, err
}

// --- Reading what came back ------------------------------------------------

// returned is what the harness printed: the result of each case, and what
// the learner's program printed besides.
type returned struct {
	results map[int]json.RawMessage
	// ms is how long each call took, measured by the harness.
	ms      map[int]int
	printed string
}

// read takes the lines behind the marker out of the output.
func read(output, marker string) returned {
	r := returned{results: map[int]json.RawMessage{}, ms: map[int]int{}}
	var other []string
	for _, line := range strings.Split(output, "\n") {
		at := strings.Index(line, marker)
		if at < 0 {
			other = append(other, line)
			continue
		}
		if at > 0 {
			other = append(other, line[:at])
		}
		var pair []json.RawMessage
		if json.Unmarshal([]byte(strings.TrimSpace(line[at+len(marker):])), &pair) != nil || len(pair) < 2 || len(pair) > 3 {
			continue
		}
		var n int
		if json.Unmarshal(pair[0], &n) == nil {
			r.results[n] = pair[1]
			if len(pair) == 3 {
				var ms int
				_ = json.Unmarshal(pair[2], &ms)
				r.ms[n] = ms
			}
		}
	}
	r.printed = strings.TrimRight(strings.Join(other, "\n"), "\n")
	return r
}

// same compares a result with the expected one: numbers by value, null as
// an empty list for lists, and in any order if the problem allows it.
func same(got, want json.RawMessage, resultType string, anyOrder bool) bool {
	g, err1 := value(got)
	w, err2 := value(want)
	if err1 != nil || err2 != nil {
		return false
	}
	listy := strings.HasSuffix(resultType, "[]") || resultType == "list"
	if listy {
		if g == nil {
			g = []any{}
		}
		if w == nil {
			w = []any{}
		}
	}
	if anyOrder {
		g, w = sorted(g), sorted(w)
	}
	return canonical(g) == canonical(w)
}

func sorted(v any) any {
	a, ok := v.([]any)
	if !ok {
		return v
	}
	keys := make([]string, len(a))
	for i, x := range a {
		keys[i] = canonical(sorted(x))
	}
	slices.Sort(keys)
	out := make([]any, len(keys))
	for i, k := range keys {
		out[i] = json.RawMessage(k)
	}
	return out
}

// canonical writes a value so that equal values are equal text.
func canonical(v any) string {
	switch x := v.(type) {
	case json.Number:
		if i, err := strconv.ParseInt(x.String(), 10, 64); err == nil {
			return strconv.FormatInt(i, 10)
		}
		return x.String()
	case json.RawMessage:
		return string(x)
	case []any:
		parts := make([]string, len(x))
		for i, e := range x {
			parts[i] = canonical(e)
		}
		return "[" + strings.Join(parts, ",") + "]"
	}
	b, _ := json.Marshal(v)
	return string(b)
}

// Judged is the verdict of a problem from what a runner answered.
func Judged(p Problem, language string, cases []int, res Result, marker string, submit bool) Result {
	return judge(p, language, cases, res, marker, submit)
}

// Package problems holds the problems of the algorithms course (spec 009)
// and reads them. Every text, example and test is written for KataLab.
package problems

import (
	"embed"
	"encoding/json"
	"fmt"
	"io/fs"
	"path"
	"strings"
	"sync"
)

//go:embed *
var files embed.FS

// Languages a problem is offered in, with the suffix of their files.
var Languages = []struct{ ID, Suffix string }{{"rust", ".rs"}, {"c", ".c"}, {"go", ".go"}, {"python", ".py"}, {"cpp", ".cpp"}}

// Required are the languages every problem has; C++ comes problem by problem.
var Required = []string{"rust", "c", "go", "python"}

// Course is course.json: the course and its patterns in order.
type Course struct {
	ID, Name, Description string
	Patterns              []Pattern
}

// Pattern is a group of problems that share an idea.
type Pattern struct {
	ID, Name string
	// Requires are the patterns that come before it on the roadmap.
	Requires []string
	Problems []string
	// Intro is Markdown, from <pattern>.md.
	Intro string `json:"-"`
}

// Param is one argument of the function, or its result.
type Param struct {
	Name string
	// Type is one of int, bool, string, int[], string[], int[][], list, tree.
	Type string
}

// Case is one test: the arguments in the order of the signature, and the
// expected result, as JSON.
type Case struct {
	Args     []json.RawMessage
	Expected json.RawMessage
	// Example: shown on the page and run by "Run". Showable: its input may be
	// shown after it failed.
	Example, Showable bool
	// Explanation of an example; empty otherwise.
	Explanation string
	// Generate makes a large case in the program instead of Args, one per
	// parameter; Size says how large it is ("n = 100,000").
	Generate []Gen
	Size     string
}

// Gen is an argument of a large case: a plain value, or ints or a text made
// by splitmix64 from a seed.
type Gen struct {
	Value      json.RawMessage
	Ints, Text int
	Min, Max   int64
	Alphabet   string
	Seed       uint64
}

// Problem is problem.json with what it names.
type Problem struct {
	ID, Title  string
	Difficulty string
	Pattern    string `json:"-"`
	// Classic is the name of the well-known pattern it trains.
	Classic  string
	Concepts []string
	// Function is its name in snake_case; Go uses camelCase.
	Function string
	Params   []Param
	Result   Param
	// AnyOrder: a list result may come in any order.
	AnyOrder bool `json:"any_order"`
	// Complexity the problem expects; LimitsMs is the time a large case may
	// take per language, measured from the reference (FR-010).
	Complexity string
	LimitsMs   map[string]int `json:"limits_ms"`
	// Naive is a solution that is right but too slow, per language; empty
	// for a problem without large cases.
	Naive map[string]string `json:"-"`
	// Statement, Limits and Explanation are Markdown.
	Statement   string `json:"-"`
	Limits      string
	Explanation string `json:"-"`
	Cases       []Case `json:"-"`
	// Langs are the languages it has, in the order of Languages.
	Langs []string `json:"-"`
	// Starter and Solution by language.
	Starter  map[string]string `json:"-"`
	Solution map[string]string `json:"-"`
}

// goIgnore heads the Go files of a problem, so that the go command does not
// take them for a package of the backend; learners never see it.
const goIgnore = "//go:build ignore\n\n"

// Types the harnesses know.
var Types = map[string]bool{"int": true, "bool": true, "string": true, "int[]": true, "string[]": true, "int[][]": true, "list": true, "tree": true}

// Load returns the course and its problems by id.
var Load = sync.OnceValues(func() (Course, map[string]Problem) {
	read := func(name ...string) []byte {
		b, err := files.ReadFile(path.Join(name...))
		if err != nil {
			panic(err)
		}
		return b
	}
	var c Course
	if err := json.Unmarshal(read("course.json"), &c); err != nil {
		panic(fmt.Errorf("course.json: %w", err))
	}
	all := map[string]Problem{}
	for i := range c.Patterns {
		pt := &c.Patterns[i]
		pt.Intro = string(read("patterns", pt.ID+".md"))
		for _, id := range pt.Problems {
			var p Problem
			if err := json.Unmarshal(read(id, "problem.json"), &p); err != nil {
				panic(fmt.Errorf("%s: %w", id, err))
			}
			if err := json.Unmarshal(read(id, "tests.json"), &p.Cases); err != nil {
				panic(fmt.Errorf("%s/tests.json: %w", id, err))
			}
			p.ID, p.Pattern = id, pt.ID
			p.Statement, p.Explanation = string(read(id, "statement.md")), string(read(id, "explanation.md"))
			p.Starter, p.Solution, p.Naive = map[string]string{}, map[string]string{}, map[string]string{}
			for _, l := range Languages {
				if !exists(path.Join(id, "starter"+l.Suffix)) {
					continue
				}
				p.Langs = append(p.Langs, l.ID)
				if exists(path.Join(id, "naive"+l.Suffix)) {
					p.Naive[l.ID] = strings.TrimPrefix(string(read(id, "naive"+l.Suffix)), goIgnore)
				}
				p.Starter[l.ID] = strings.TrimPrefix(string(read(id, "starter"+l.Suffix)), goIgnore)
				p.Solution[l.ID] = strings.TrimPrefix(string(read(id, "solution"+l.Suffix)), goIgnore)
			}
			all[id] = p
		}
	}
	return c, all
})

// exists is for tests.
func exists(name string) bool {
	_, err := fs.Stat(files, name)
	return err == nil
}

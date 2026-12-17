// Package exercises holds the courses' files and reads them; README.md says
// where they come from.
package exercises

import (
	"embed"
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"path"
	"sync"
)

//go:embed *
var files embed.FS

// Course is a course.json. What it only names there (sources, solutions,
// introductions) is read too.
type Course struct {
	ID, Name, Description, Language string
	// Origin is the address of the collection.
	Origin, License, Credits string
	Lessons                  []Lesson
}

// Lesson is a group of exercises.
type Lesson struct {
	ID, Name string
	// Intro is Markdown.
	Intro     string `json:"-"`
	Exercises []Exercise
}

// Exercise is one file to work on.
type Exercise struct {
	// ID is unique among all courses, "rustlings/if1"; the file has only the
	// part after the course.
	ID, Name string
	// Language of its course.
	Language string `json:"-"`
	// Description is one sentence, Hint is Markdown; either may be empty.
	Description, Hint string
	Source, Solution  string `json:"-"`
	HasTests          bool   `json:"has_tests"`
	StrictLints       bool   `json:"strict_lints"`
	// SolvedAsIs: the original already works.
	SolvedAsIs bool `json:"solved_as_is"`
	// Relax names warnings that do not count.
	Relax []string
	// Files are read by the program, by name.
	Files map[string]string `json:"-"`
	// FileNames is what the course.json says about them.
	FileNames []string `json:"files"`
	// Concepts it trains, the main one first; from tags/<course>.json.
	Concepts []string `json:"-"`
}

// Area is a group of concepts.
type Area struct{ ID, Name, About string }

// Concept is an idea that exercises train. Its id never changes.
type Concept struct{ ID, Name, Area, Explanation string }

// Concepts are the areas and concepts of concepts.json, in their order.
type Concepts struct {
	Areas    []Area
	Concepts []Concept
}

// LoadConcepts returns concepts.json.
var LoadConcepts = sync.OnceValue(func() Concepts {
	b, err := files.ReadFile("concepts.json")
	if err != nil {
		panic(err)
	}
	var c Concepts
	if err := json.Unmarshal(b, &c); err != nil {
		panic(fmt.Errorf("concepts.json: %w", err))
	}
	return c
})

// Explainer is a page of the web app (webui/src/lib/explain/explainers.ts)
// with the concepts it explains, the main one first.
type Explainer struct {
	ID       string
	Concepts []string
}

// LoadExplainers returns explainers.json.
var LoadExplainers = sync.OnceValue(func() []Explainer {
	b, err := files.ReadFile("explainers.json")
	if err != nil {
		panic(err)
	}
	var list []Explainer
	if err := json.Unmarshal(b, &list); err != nil {
		panic(fmt.Errorf("explainers.json: %w", err))
	}
	return list
})

// tags reads tags/<course>.json: an exercise's id within its course to its
// concepts. A course without the file has no tags.
func tags(course string) map[string][]string {
	b, err := files.ReadFile("tags/" + course + ".json")
	if errors.Is(err, fs.ErrNotExist) {
		return nil
	}
	if err != nil {
		panic(err)
	}
	var t map[string][]string
	if err := json.Unmarshal(b, &t); err != nil {
		panic(fmt.Errorf("tags/%s.json: %w", course, err))
	}
	return t
}

var suffix = map[string]string{"rust": ".rs", "c": ".c", "go": ".go", "python": ".py"}

// Load returns every course, in the order of the folders' names backwards, so
// that Rustlings comes first. The files are part of the program, so a mistake
// in them is a mistake in the program.
var Load = sync.OnceValue(func() []Course {
	found, err := fs.Glob(files, "*/course.json")
	if err != nil {
		panic(err)
	}
	var list []Course
	for i := len(found) - 1; i >= 0; i-- {
		list = append(list, load(path.Dir(found[i])))
	}
	return list
})

func load(dir string) Course {
	read := func(name ...string) string {
		b, err := files.ReadFile(path.Join(append([]string{dir}, name...)...))
		if err != nil {
			panic(err)
		}
		return string(b)
	}
	var c Course
	if err := json.Unmarshal([]byte(read("course.json")), &c); err != nil {
		panic(fmt.Errorf("%s: %w", dir, err))
	}
	ext, ok := suffix[c.Language]
	if !ok {
		panic(fmt.Errorf("%s: unknown language %q", dir, c.Language))
	}
	tagged := tags(c.ID)
	for i := range c.Lessons {
		l := &c.Lessons[i]
		l.Intro = read(l.ID, "README.md")
		for k := range l.Exercises {
			e := &l.Exercises[k]
			e.Concepts = tagged[e.ID]
			e.ID, e.Language = c.ID+"/"+e.ID, c.Language
			e.Source, e.Solution = read(l.ID, e.Name+ext), read(l.ID, e.Name+".solution"+ext)
			for _, f := range e.FileNames {
				if e.Files == nil {
					e.Files = map[string]string{}
				}
				e.Files[f] = read(l.ID, f)
			}
		}
	}
	return c
}

// All returns the exercises of every course in order.
func All() []Exercise {
	var list []Exercise
	for _, c := range Load() {
		for _, l := range c.Lessons {
			list = append(list, l.Exercises...)
		}
	}
	return list
}

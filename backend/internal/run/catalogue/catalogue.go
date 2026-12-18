// Package catalogue tells module run how the built-in exercises are checked.
package catalogue

import (
	"katalab/asm"
	"katalab/exercises"
	"katalab/internal/run"
	"katalab/problems"
)

// Catalogue implements run.Catalogue.
type Catalogue map[string]run.Exercise

var _ run.Catalogue = Catalogue{}

// Exercise implements run.Catalogue.
func (c Catalogue) Exercise(id string) (run.Exercise, bool) {
	e, ok := c[id]
	return e, ok
}

// Embedded returns the built-in exercises.
func Embedded() Catalogue {
	c := Catalogue{}
	for _, e := range exercises.All() {
		c[e.ID] = run.Exercise{
			ID: e.ID, Language: e.Language, HasTests: e.HasTests, StrictLints: e.StrictLints, Files: e.Files, Relax: e.Relax,
		}
	}
	ac, exercises := asm.Load()
	for _, l := range ac.Lessons {
		for _, id := range l.Exercises {
			full := ac.ID + "/" + id
			c[full] = run.Exercise{ID: full, Language: "asm", Files: exercises[id].Files()}
		}
	}
	course, all := problems.Load()
	for _, pt := range course.Patterns {
		for _, id := range pt.Problems {
			p := Problem(all[id])
			for _, l := range all[id].Langs {
				full := ProblemExercise(course.ID, id, l)
				c[full] = run.Exercise{ID: full, Language: l, Problem: &p}
			}
		}
	}
	return c
}

// ProblemExercise is the exercise id of a problem in one language: works,
// runs and solved states hang on it.
func ProblemExercise(course, problem, language string) string {
	return course + "/" + problem + "/" + language
}

// Problem is how run checks a problem.
func Problem(p problems.Problem) run.Problem {
	out := run.Problem{
		Function: p.Function, Result: run.Param{Name: p.Result.Name, Type: p.Result.Type}, AnyOrder: p.AnyOrder,
		LimitsMs: p.LimitsMs, Complexity: p.Complexity,
	}
	for _, a := range p.Params {
		out.Params = append(out.Params, run.Param{Name: a.Name, Type: a.Type})
	}
	for _, k := range p.Cases {
		c := run.Case{Args: k.Args, Expected: k.Expected, Example: k.Example, Showable: k.Showable, Size: k.Size}
		for _, g := range k.Generate {
			c.Generate = append(c.Generate, run.Gen{Value: g.Value, Ints: g.Ints, Text: g.Text, Min: g.Min, Max: g.Max, Alphabet: g.Alphabet, Seed: g.Seed})
		}
		out.Cases = append(out.Cases, c)
	}
	return out
}

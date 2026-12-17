// Package catalogue reads the courses that are built into the binary.
package catalogue

import (
	"bytes"
	"encoding/json"
	"strings"

	"katalab/exercises"
	"katalab/internal/course"
	"katalab/problems"
)

// Catalogue implements course.Catalogue.
type Catalogue struct {
	courses    []course.Course
	byID       map[string]course.Exercise
	areas      []course.Area
	concepts   []course.Concept
	explainers []course.Explainer
}

var _ course.Catalogue = Catalogue{}

// Courses implements course.Catalogue.
func (c Catalogue) Courses() []course.Course { return c.courses }

// Concepts implements course.Catalogue.
func (c Catalogue) Concepts() ([]course.Area, []course.Concept) { return c.areas, c.concepts }

// Explainers implements course.Catalogue.
func (c Catalogue) Explainers() []course.Explainer { return c.explainers }

// Exercise implements course.Catalogue.
func (c Catalogue) Exercise(id string) (course.Exercise, bool) {
	e, ok := c.byID[id]
	return e, ok
}

// Embedded returns the built-in courses.
func Embedded() Catalogue {
	c := Catalogue{byID: map[string]course.Exercise{}}
	for _, from := range exercises.Load() {
		to := course.Course{
			Kind: "exercises",
			ID:   from.ID, Name: from.Name, Description: from.Description, Language: from.Language,
			Origin: from.Origin, License: from.License, Credits: from.Credits,
		}
		for _, l := range from.Lessons {
			lesson := course.Lesson{ID: l.ID, Name: l.Name, Intro: l.Intro}
			for _, e := range l.Exercises {
				ex := course.Exercise{
					ID: e.ID, Name: e.Name, Language: e.Language, Description: e.Description, Hint: e.Hint,
					Intro: l.Intro, Source: e.Source, Solution: e.Solution, Concepts: e.Concepts,
				}
				lesson.Exercises = append(lesson.Exercises, ex)
				c.byID[e.ID] = ex
			}
			to.Lessons = append(to.Lessons, lesson)
		}
		c.courses = append(c.courses, to)
	}
	c.courses = append(c.courses, c.problems())
	all := exercises.LoadConcepts()
	for _, a := range all.Areas {
		c.areas = append(c.areas, course.Area{ID: a.ID, Name: a.Name, About: a.About})
	}
	for _, k := range all.Concepts {
		c.concepts = append(c.concepts, course.Concept{ID: k.ID, Name: k.Name, Area: k.Area, Explanation: k.Explanation})
	}
	for _, x := range exercises.LoadExplainers() {
		c.explainers = append(c.explainers, course.Explainer{ID: x.ID, Concepts: x.Concepts})
	}
	return c
}

// problems adds the algorithms course: one summary per problem in its
// pattern, and one exercise per problem and language (spec 009).
func (c Catalogue) problems() course.Course {
	pc, all := problems.Load()
	to := course.Course{ID: pc.ID, Name: pc.Name, Description: pc.Description, Kind: "problems", License: "AGPL-3.0-or-later", Credits: "Written for KataLab"}
	for _, pt := range pc.Patterns {
		lesson := course.Lesson{ID: pt.ID, Name: pt.Name, Intro: pt.Intro, Requires: pt.Requires}
		for _, id := range pt.Problems {
			p := all[id]
			info := &course.Problem{ID: id, Title: p.Title, Difficulty: p.Difficulty, Classic: p.Classic, Limits: p.Limits, Explanation: p.Explanation}
			for _, l := range problems.Languages {
				info.Languages = append(info.Languages, l.ID)
			}
			for _, k := range p.Cases {
				if !k.Example {
					continue
				}
				var args []string
				for i, a := range k.Args {
					args = append(args, p.Params[i].Name+" = "+compact(a))
				}
				info.Examples = append(info.Examples, course.Example{Input: strings.Join(args, "\n"), Expected: compact(k.Expected), Explanation: k.Explanation})
			}
			lesson.Exercises = append(lesson.Exercises, course.Exercise{
				ID: pc.ID + "/" + id, Name: p.Title, Description: p.Classic, Intro: p.Statement, Concepts: p.Concepts, Problem: info,
			})
			for _, l := range problems.Languages {
				v := info.Variant(pc.ID, l.ID)
				c.byID[v] = course.Exercise{
					ID: v, Name: p.Title, Language: l.ID, Intro: p.Statement,
					Source: p.Starter[l.ID], Solution: p.Solution[l.ID], Concepts: p.Concepts, Problem: info,
				}
			}
		}
		to.Lessons = append(to.Lessons, lesson)
	}
	return to
}

func compact(raw json.RawMessage) string {
	var b bytes.Buffer
	if json.Compact(&b, raw) != nil {
		return string(raw)
	}
	return b.String()
}

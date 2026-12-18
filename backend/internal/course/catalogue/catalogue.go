// Package catalogue reads the courses that are built into the binary.
package catalogue

import (
	"bytes"
	"encoding/json"
	"katalab/asm"
	"strings"

	"katalab/design"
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
	c.courses = append(c.courses, c.assembly(), c.problems(), c.design())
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

// assembly adds the assembly course: exercises like those of Clings, in
// x86-64 assembly (spec 011).
func (c Catalogue) assembly() course.Course {
	ac, all := asm.Load()
	to := course.Course{
		Kind: "exercises", ID: ac.ID, Name: ac.Name, Description: ac.Description, Language: "asm",
		License: "AGPL-3.0-or-later", Credits: "Written for KataLab",
	}
	for _, l := range ac.Lessons {
		lesson := course.Lesson{ID: l.ID, Name: l.Name, Intro: l.Intro}
		for _, id := range l.Exercises {
			e := all[id]
			ex := course.Exercise{
				ID: ac.ID + "/" + id, Name: e.Title, Language: "asm", Description: e.Description, Hint: e.Hint,
				Intro: e.Task, Source: e.Starter, Solution: e.Solution, Concepts: e.Concepts,
			}
			lesson.Exercises = append(lesson.Exercises, ex)
			c.byID[ex.ID] = ex
		}
		to.Lessons = append(to.Lessons, lesson)
	}
	return to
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
			info := &course.Problem{ID: id, Title: p.Title, Difficulty: p.Difficulty, Classic: p.Classic, Limits: p.Limits, Explanation: p.Explanation, Languages: p.Langs}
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
			for _, l := range p.Langs {
				v := info.Variant(pc.ID, l)
				c.byID[v] = course.Exercise{
					ID: v, Name: p.Title, Language: l, Intro: p.Statement,
					Source: p.Starter[l], Solution: p.Solution[l], Concepts: p.Concepts, Problem: info,
				}
			}
		}
		to.Lessons = append(to.Lessons, lesson)
	}
	return to
}

// design adds the system design course: parts of lessons and tasks (spec 010).
func (c Catalogue) design() course.Course {
	dc, lessons := design.Load()
	tasks := design.Tasks()
	to := course.Course{ID: dc.ID, Name: dc.Name, Description: dc.Description, Kind: "design", License: "AGPL-3.0-or-later", Credits: "Written for KataLab"}
	for _, p := range dc.Parts {
		part := course.Lesson{ID: p.ID, Name: p.Name, Intro: p.Intro}
		for _, id := range p.Entries {
			if t, ok := tasks[id]; ok {
				e := course.Exercise{ID: dc.ID + "/" + id, Name: t.Title, Description: t.Summary, Concepts: t.Concepts, Source: course.EmptyDesign, Task: task(t)}
				part.Exercises = append(part.Exercises, e)
				c.byID[e.ID] = e
				continue
			}
			l, ok := lessons[id]
			if !ok {
				continue
			}
			dl := &course.DesignLesson{Question: l.Question, Summary: l.Summary, Rule: l.Rule}
			for _, k := range l.Checks {
				check := course.Check{
					ID: k.ID, Kind: course.CheckKind(k.Kind), Question: k.Question, Correct: k.Correct, Items: k.Items,
					Value: k.Value, Factor: k.Factor, Unit: k.Unit, Worked: k.Worked, Why: k.Why,
				}
				for _, o := range k.Options {
					check.Options = append(check.Options, course.Option{Text: o.Text, Why: o.Why})
				}
				dl.Checks = append(dl.Checks, check)
			}
			e := course.Exercise{ID: dc.ID + "/" + id, Name: l.Title, Description: l.Question, Intro: l.More, Concepts: l.Concepts, Lesson: dl}
			part.Exercises = append(part.Exercises, e)
			c.byID[e.ID] = e
		}
		to.Lessons = append(to.Lessons, part)
	}
	return to
}

func task(t design.Task) *course.DesignTask {
	out := &course.DesignTask{
		Product: t.Product, Functional: t.Functional, NonFunctional: t.NonFunctional,
		MaxBoxes: t.Limits.Boxes, MaxArrows: t.Limits.Arrows, Example: compact(t.Example),
	}
	for _, s := range course.Steps {
		s.Prompt = t.Prompts[s.ID]
		out.Steps = append(out.Steps, s)
	}
	for _, p := range t.Rubric {
		out.Rubric = append(out.Rubric, course.RubricPoint{ID: p.ID, Text: p.Text, Must: p.Must, Lesson: p.Lesson})
	}
	return out
}

func compact(raw json.RawMessage) string {
	var b bytes.Buffer
	if json.Compact(&b, raw) != nil {
		return string(raw)
	}
	return b.String()
}

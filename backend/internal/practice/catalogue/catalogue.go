// Package catalogue gives the concept map the concepts and tags that are built
// into the binary.
package catalogue

import (
	"katalab/asm"
	"slices"
	"strings"

	"katalab/design"
	"katalab/exercises"
	"katalab/internal/practice"
	"katalab/problems"
)

// Minutes of a problem by its difficulty, of a lesson and of a design task
// of system design.
var (
	problemMinutes = map[string]int{"easy": 10, "medium": 15, "hard": 20}
	lessonMinutes  = 6
	taskMinutes    = 30
)

// Catalogue implements practice.Catalogue.
type Catalogue struct {
	concepts []practice.Concept
	areas    []string
	tags     map[string][]practice.Tag
	exists   map[string]bool
	// countsFor leads a problem in one language to the problem.
	countsFor  map[string]string
	exercises  []practice.Exercise
	explainers []practice.Explainer
}

var _ practice.Catalogue = Catalogue{}

// Embedded returns the built-in concepts and tags.
func Embedded() Catalogue {
	c := Catalogue{tags: map[string][]practice.Tag{}, exists: map[string]bool{}, countsFor: map[string]string{}}
	for _, k := range exercises.LoadConcepts().Concepts {
		c.concepts = append(c.concepts, practice.Concept{ID: k.ID, Name: k.Name, Area: k.Area})
		if !slices.Contains(c.areas, k.Area) {
			c.areas = append(c.areas, k.Area)
		}
	}
	for _, course := range exercises.Load() {
		for _, l := range course.Lessons {
			for _, e := range l.Exercises {
				c.exists[e.ID] = true
				for i, k := range e.Concepts {
					c.tags[e.ID] = append(c.tags[e.ID], practice.Tag{Concept: k, Main: i == 0})
				}
				c.exercises = append(c.exercises, practice.Exercise{
					ID: e.ID, Name: e.Name, Course: course.ID, CourseName: course.Name, Language: practice.Language(course.Language),
					Quiz: strings.HasPrefix(e.Name, "quiz"), Concepts: e.Concepts,
				})
			}
		}
	}
	c.assembly()
	c.problems()
	c.design()
	for _, x := range exercises.LoadExplainers() {
		c.explainers = append(c.explainers, practice.Explainer{ID: x.ID, Concepts: x.Concepts})
	}
	return c
}

// Areas implements practice.Catalogue.
// add notes one exercise with its tags.
func (c *Catalogue) add(e practice.Exercise) {
	c.exists[e.ID] = true
	for i, k := range e.Concepts {
		c.tags[e.ID] = append(c.tags[e.ID], practice.Tag{Concept: k, Main: i == 0})
	}
	c.exercises = append(c.exercises, e)
}

// assembly adds the assembly course; it is in no language of the profile's
// choice, as algorithms is (spec 011).
func (c *Catalogue) assembly() {
	ac, all := asm.Load()
	for _, l := range ac.Lessons {
		for _, id := range l.Exercises {
			e := all[id]
			c.add(practice.Exercise{
				ID: ac.ID + "/" + id, Name: e.Title, Course: ac.ID, CourseName: ac.Name, NoReview: true, Concepts: e.Concepts,
			})
		}
	}
}

// problems adds the algorithms course: one exercise per problem, whatever
// language it is solved in (spec 009 FR-012).
func (c *Catalogue) problems() {
	pc, all := problems.Load()
	for _, pt := range pc.Patterns {
		for _, id := range pt.Problems {
			p := all[id]
			e := practice.Exercise{
				ID: pc.ID + "/" + id, Name: p.Title, Course: pc.ID, CourseName: pc.Name,
				Minutes: problemMinutes[p.Difficulty], NoReview: true, Concepts: p.Concepts,
			}
			c.add(e)
			for _, l := range p.Langs {
				v := e.ID + "/" + l
				c.exists[v], c.countsFor[v] = true, e.ID
			}
		}
	}
}

// design adds the lessons and tasks of system design (spec 010).
func (c *Catalogue) design() {
	dc, lessons := design.Load()
	tasks := design.Tasks()
	for _, p := range dc.Parts {
		for _, id := range p.Entries {
			e := practice.Exercise{ID: dc.ID + "/" + id, Course: dc.ID, CourseName: dc.Name, NoReview: true}
			if t, ok := tasks[id]; ok {
				e.Name, e.Minutes, e.Concepts = t.Title, taskMinutes, t.Concepts
			} else if l, ok := lessons[id]; ok {
				e.Name, e.Minutes, e.Concepts = l.Title, lessonMinutes, l.Concepts
			} else {
				continue
			}
			c.add(e)
		}
	}
}

// CountsFor implements practice.Catalogue.
func (c Catalogue) CountsFor(exercise string) string {
	if to, ok := c.countsFor[exercise]; ok {
		return to
	}
	return exercise
}

func (c Catalogue) Areas() []string { return c.areas }

// Exercises implements practice.Catalogue.
func (c Catalogue) Exercises() []practice.Exercise { return c.exercises }

// Explainers implements practice.Catalogue.
func (c Catalogue) Explainers() []practice.Explainer { return c.explainers }

// Concepts implements practice.Catalogue.
func (c Catalogue) Concepts() []practice.Concept { return c.concepts }

// Tags implements practice.Catalogue.
func (c Catalogue) Tags() map[string][]practice.Tag { return c.tags }

// Exists implements practice.Catalogue.
func (c Catalogue) Exists(exercise string) bool { return c.exists[exercise] }

// Package catalogue gives the concept map the concepts and tags that are built
// into the binary.
package catalogue

import (
	"slices"
	"strings"

	"katalab/exercises"
	"katalab/internal/practice"
)

// Catalogue implements practice.Catalogue.
type Catalogue struct {
	concepts   []practice.Concept
	areas      []string
	tags       map[string][]practice.Tag
	exists     map[string]bool
	exercises  []practice.Exercise
	explainers []practice.Explainer
}

var _ practice.Catalogue = Catalogue{}

// Embedded returns the built-in concepts and tags.
func Embedded() Catalogue {
	c := Catalogue{tags: map[string][]practice.Tag{}, exists: map[string]bool{}}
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
	for _, x := range exercises.LoadExplainers() {
		c.explainers = append(c.explainers, practice.Explainer{ID: x.ID, Concepts: x.Concepts})
	}
	return c
}

// Areas implements practice.Catalogue.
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

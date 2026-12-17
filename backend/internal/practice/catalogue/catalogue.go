// Package catalogue gives the concept map the concepts and tags that are built
// into the binary.
package catalogue

import (
	"katalab/exercises"
	"katalab/internal/practice"
)

// Catalogue implements practice.Catalogue.
type Catalogue struct {
	concepts []practice.Concept
	tags     map[string][]practice.Tag
	exists   map[string]bool
}

var _ practice.Catalogue = Catalogue{}

// Embedded returns the built-in concepts and tags.
func Embedded() Catalogue {
	c := Catalogue{tags: map[string][]practice.Tag{}, exists: map[string]bool{}}
	for _, k := range exercises.LoadConcepts().Concepts {
		c.concepts = append(c.concepts, practice.Concept{ID: k.ID, Area: k.Area})
	}
	for _, e := range exercises.All() {
		c.exists[e.ID] = true
		for i, k := range e.Concepts {
			c.tags[e.ID] = append(c.tags[e.ID], practice.Tag{Concept: k, Main: i == 0})
		}
	}
	return c
}

// Concepts implements practice.Catalogue.
func (c Catalogue) Concepts() []practice.Concept { return c.concepts }

// Tags implements practice.Catalogue.
func (c Catalogue) Tags() map[string][]practice.Tag { return c.tags }

// Exists implements practice.Catalogue.
func (c Catalogue) Exists(exercise string) bool { return c.exists[exercise] }

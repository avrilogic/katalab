// Package catalogue tells module run how the built-in exercises are checked.
package catalogue

import (
	"katalab/exercises"
	"katalab/internal/run"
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
	return c
}

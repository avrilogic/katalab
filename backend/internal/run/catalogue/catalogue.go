// Package catalogue reads the exercises that are built into the binary.
package catalogue

import (
	"encoding/json"
	"io/fs"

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

// Embedded returns the built-in exercises. They are part of the program, so
// a mistake in them is a mistake in the program.
func Embedded() Catalogue {
	raw, err := fs.ReadFile(exercises.Files, "index.json")
	if err != nil {
		panic(err)
	}
	var list []struct {
		ID          string `json:"id"`
		Language    string `json:"language"`
		HasTests    bool   `json:"has_tests"`
		StrictLints bool   `json:"strict_lints"`
	}
	if err := json.Unmarshal(raw, &list); err != nil {
		panic(err)
	}
	c := Catalogue{}
	for _, e := range list {
		c[e.ID] = run.Exercise{ID: e.ID, Language: e.Language, HasTests: e.HasTests, StrictLints: e.StrictLints}
	}
	return c
}

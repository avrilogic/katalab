package problems

import (
	"encoding/json"
	"slices"
	"strings"
	"testing"

	"katalab/exercises"
)

// FR-001 and FR-002: every problem is complete and fits its signature.
func TestComplete(t *testing.T) {
	c, all := Load()
	concepts := map[string]bool{}
	for _, k := range exercises.LoadConcepts().Concepts {
		concepts[k.ID] = true
	}
	patterns := map[string]bool{}
	count := 0
	for _, pt := range c.Patterns {
		for _, r := range pt.Requires {
			if !patterns[r] {
				t.Errorf("%s requires %s, which does not come before it", pt.ID, r)
			}
		}
		patterns[pt.ID] = true
		if strings.TrimSpace(pt.Intro) == "" {
			t.Errorf("pattern %s has no introduction", pt.ID)
		}
		for _, id := range pt.Problems {
			count++
			p := all[id]
			if p.Title == "" || p.Statement == "" || p.Explanation == "" || p.Limits == "" || p.Classic == "" || p.Function == "" {
				t.Errorf("%s: something is missing", id)
			}
			if !slices.Contains([]string{"easy", "medium", "hard"}, p.Difficulty) {
				t.Errorf("%s: difficulty %q", id, p.Difficulty)
			}
			for _, k := range p.Concepts {
				if !concepts[k] {
					t.Errorf("%s: unknown concept %q", id, k)
				}
			}
			for _, a := range append(slices.Clone(p.Params), p.Result) {
				if !Types[a.Type] {
					t.Errorf("%s: type %q", id, a.Type)
				}
			}
			examples := 0
			for i, k := range p.Cases {
				args := len(k.Args)
				if len(k.Generate) > 0 {
					args = len(k.Generate)
				}
				if args != len(p.Params) || !json.Valid(k.Expected) || (len(k.Generate) > 0) != (k.Size != "") {
					t.Errorf("%s case %d does not fit the signature", id, i)
				}
				if k.Example {
					examples++
				}
			}
			if examples < 2 || examples > 3 || len(p.Cases) < 7 {
				t.Errorf("%s: %d examples of %d cases", id, examples, len(p.Cases))
			}
			for _, l := range Required {
				if !slices.Contains(p.Langs, l) {
					t.Errorf("%s: no %s", id, l)
				}
			}
			for _, l := range p.Langs {
				if p.Starter[l] == "" || p.Solution[l] == "" {
					t.Errorf("%s: no starter or solution in %s", id, l)
				}
			}
		}
	}
	if count != 54 || len(all) != count || !exists("course.json") {
		t.Errorf("%d problems", count)
	}
}

package asm

import (
	"strings"
	"testing"

	"katalab/exercises"
)

// FR-001 to FR-003: every exercise is complete, names known concepts of its
// area, and is either a program with an expected end or a function with a
// harness.
func TestComplete(t *testing.T) {
	c, all := Load()
	area := map[string]string{}
	for _, k := range exercises.LoadConcepts().Concepts {
		area[k.ID] = k.Area
	}
	seen := map[string]bool{}
	for _, l := range c.Lessons {
		if l.ID == "" || l.Name == "" || strings.TrimSpace(l.Intro) == "" || len(l.Exercises) == 0 {
			t.Errorf("lesson %q is not complete", l.ID)
		}
		for _, id := range l.Exercises {
			if seen[id] {
				t.Errorf("%s is in the course twice", id)
			}
			seen[id] = true
			e := all[id]
			if e.Title == "" || e.Description == "" || strings.TrimSpace(e.Task) == "" || strings.TrimSpace(e.Hint) == "" ||
				e.Starter == "" || e.Solution == "" || e.Starter == e.Solution {
				t.Errorf("%s: something is missing", id)
			}
			if len(e.Concepts) == 0 || len(e.Concepts) > 3 || area[e.Concepts[0]] != "lowlevel" {
				t.Errorf("%s: concepts %v", id, e.Concepts)
			}
			for _, k := range e.Concepts {
				if area[k] == "" {
					t.Errorf("%s: unknown concept %q", id, k)
				}
			}
			if e.Harness == "" && e.Exit == nil && e.Output == "" {
				t.Errorf("%s: a program without an expected exit code or output", id)
			}
			if e.Harness != "" && !strings.Contains(e.Harness, "int main(void)") {
				t.Errorf("%s: the harness has no main", id)
			}
			if e.Harness == "" && !strings.Contains(e.Solution, "_start") {
				t.Errorf("%s: a program without _start", id)
			}
		}
	}
	if len(seen) < 15 || len(all) != len(seen) {
		t.Errorf("%d exercises", len(seen))
	}
	for id := range all {
		if strings.ContainsAny(id, "/ ") {
			t.Errorf("id %q", id)
		}
	}
}

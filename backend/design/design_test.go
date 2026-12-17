package design

import (
	"encoding/json"
	"os"
	"path"
	"slices"
	"strings"
	"testing"

	"katalab/exercises"
)

// FR-001 to FR-003: every entry is complete, names known concepts of the
// area, and every check can be answered.
func TestLessons(t *testing.T) {
	c, lessons := Load()
	tasks := Tasks()
	known := map[string]bool{}
	for _, k := range exercises.LoadConcepts().Concepts {
		known[k.ID] = k.Area == "design"
	}
	seen := map[string]bool{}
	count := 0
	for _, p := range c.Parts {
		if p.ID == "" || p.Name == "" || p.Intro == "" || len(p.Entries) == 0 {
			t.Errorf("part %q is not complete", p.ID)
		}
		for _, id := range p.Entries {
			if seen[id] {
				t.Errorf("%s is in the course twice", id)
			}
			seen[id] = true
			l, ok := lessons[id]
			if _, task := tasks[id]; task {
				continue
			}
			if !ok {
				t.Errorf("%s has no lesson", id)
				continue
			}
			count++
			if l.Title == "" || l.Question == "" || l.Summary == "" || l.Rule == "" {
				t.Errorf("%s: title, question, summary or rule missing", id)
			}
			if n := len(l.Concepts); n < 1 || n > 3 {
				t.Errorf("%s has %d concepts", id, n)
			}
			for _, k := range l.Concepts {
				if !known[k] {
					t.Errorf("%s: concept %q is not one of system design", id, k)
				}
			}
			if len(l.Checks) < 3 {
				t.Errorf("%s has %d checks, at least 3 are wanted", id, len(l.Checks))
			}
			ids := map[string]bool{}
			for _, k := range l.Checks {
				if k.ID == "" || ids[k.ID] || strings.TrimSpace(k.Question) == "" {
					t.Errorf("%s: check %q has no id, the same as another or no question", id, k.ID)
				}
				ids[k.ID] = true
				switch k.Kind {
				case "choice":
					if len(k.Options) < 2 || len(k.Options) > 5 || k.Correct < 0 || k.Correct >= len(k.Options) {
						t.Errorf("%s/%s: a choice needs 2 to 5 options and a right one", id, k.ID)
					}
					for _, o := range k.Options {
						if o.Text == "" || o.Why == "" {
							t.Errorf("%s/%s: every option needs its text and why", id, k.ID)
						}
					}
				case "order":
					if len(k.Items) < 3 || len(k.Items) > 7 || k.Why == "" {
						t.Errorf("%s/%s: an order needs 3 to 7 items and a why", id, k.ID)
					}
				case "estimate":
					if k.Value <= 0 || k.Factor < 1.1 || k.Factor > 10 || k.Unit == "" || k.Worked == "" {
						t.Errorf("%s/%s: an estimate needs a value, a factor from 1.1 to 10, a unit and the worked calculation", id, k.ID)
					}
				default:
					t.Errorf("%s/%s: there is no kind %q", id, k.ID, k.Kind)
				}
			}
		}
	}
	if count < 8 {
		t.Errorf("%d lessons; the first part needs at least 8 (SC-001)", count)
	}
	// No file that the course does not name.
	entries, _ := os.ReadDir("lessons")
	for _, e := range entries {
		if id := strings.TrimSuffix(e.Name(), path.Ext(e.Name())); !seen[id] {
			t.Errorf("lessons/%s belongs to no part", e.Name())
		}
	}
}

var kinds = []string{"client", "dns", "cdn", "load_balancer", "service", "cache", "database", "queue", "object_storage", "worker", "search_index", "external"}

// SC-001, FR-002, FR-003: four tasks, each complete, with a rubric whose
// must-haves point to lessons of the course, and an example that fits the
// task's own limits.
func TestTasks(t *testing.T) {
	c, lessons := Load()
	tasks := Tasks()
	known := map[string]bool{}
	for _, k := range exercises.LoadConcepts().Concepts {
		known[k.ID] = k.Area == "design"
	}
	count := 0
	for _, p := range c.Parts {
		for _, id := range p.Entries {
			task, ok := tasks[id]
			if !ok {
				continue
			}
			count++
			if task.Title == "" || task.Summary == "" || task.Product == "" || len(task.Functional) < 2 || len(task.NonFunctional) < 2 {
				t.Errorf("%s: title, summary, product or requirements missing", id)
			}
			for _, step := range []string{"requirements", "estimates", "api", "data", "diagram", "deep", "tradeoffs"} {
				if task.Prompts[step] == "" {
					t.Errorf("%s: no prompt for the step %s", id, step)
				}
			}
			if task.Limits.Boxes < 8 || task.Limits.Boxes > 30 || task.Limits.Arrows < task.Limits.Boxes || task.Limits.Arrows > 50 {
				t.Errorf("%s: limits %+v", id, task.Limits)
			}
			for _, k := range task.Concepts {
				if !known[k] {
					t.Errorf("%s: concept %q is not one of system design", id, k)
				}
			}
			musts, ids := 0, map[string]bool{}
			for _, r := range task.Rubric {
				if r.ID == "" || ids[r.ID] || r.Text == "" {
					t.Errorf("%s: rubric point %q", id, r.ID)
				}
				ids[r.ID] = true
				if _, ok := lessons[r.Lesson]; !ok {
					t.Errorf("%s/%s points to %q, which is no lesson", id, r.ID, r.Lesson)
				}
				if r.Must {
					musts++
				}
			}
			if musts < 3 || len(task.Rubric) > 12 {
				t.Errorf("%s: %d must-haves of %d points", id, musts, len(task.Rubric))
			}
			var ex struct {
				V       int
				Steps   map[string]string
				Diagram struct {
					Boxes  []struct{ ID, Kind, Label, DB string }
					Arrows []struct{ From, To string }
				}
			}
			if err := json.Unmarshal(task.Example, &ex); err != nil || ex.V != 1 {
				t.Errorf("%s: example: %v", id, err)
				continue
			}
			if len(ex.Steps) < 5 || len(ex.Diagram.Boxes) < 4 || len(ex.Diagram.Boxes) > task.Limits.Boxes || len(ex.Diagram.Arrows) > task.Limits.Arrows {
				t.Errorf("%s: the example has %d steps, %d boxes and %d arrows", id, len(ex.Steps), len(ex.Diagram.Boxes), len(ex.Diagram.Arrows))
			}
			boxes := map[string]bool{}
			for _, b := range ex.Diagram.Boxes {
				if boxes[b.ID] || !slices.Contains(kinds, b.Kind) || b.Label == "" || (b.DB != "" && b.Kind != "database") {
					t.Errorf("%s: example box %+v", id, b)
				}
				boxes[b.ID] = true
			}
			for _, a := range ex.Diagram.Arrows {
				if !boxes[a.From] || !boxes[a.To] {
					t.Errorf("%s: example arrow %+v", id, a)
				}
			}
		}
	}
	if count < 4 {
		t.Errorf("%d tasks; the first part needs 4 (SC-001)", count)
	}
}

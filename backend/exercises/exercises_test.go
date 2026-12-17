package exercises

import "testing"

func TestLoad(t *testing.T) {
	courses := Load()
	if len(courses) != 2 || courses[0].ID != "rustlings" || courses[1].ID != "clings" {
		t.Fatalf("%d courses", len(courses))
	}
	seen := map[string]bool{}
	for _, e := range All() {
		if seen[e.ID] {
			t.Errorf("%s exists twice", e.ID)
		}
		seen[e.ID] = true
		if e.Source == "" || e.Solution == "" {
			t.Errorf("%s: source or solution is missing", e.ID)
		}
		if e.Hint == "" && e.Description == "" {
			t.Errorf("%s has neither hint nor description", e.ID)
		}
	}
	if len(seen) != 95+80 {
		t.Errorf("%d exercises", len(seen))
	}
}

// FR-002: one to three known concepts per exercise, and no tag for an
// exercise that does not exist.
func TestTags(t *testing.T) {
	c := LoadConcepts()
	areas, known := map[string]bool{}, map[string]bool{}
	for _, a := range c.Areas {
		areas[a.ID] = true
	}
	for _, k := range c.Concepts {
		if known[k.ID] || !areas[k.Area] || k.Name == "" || k.Explanation == "" {
			t.Errorf("concept %q: twice, without a known area, a name or an explanation", k.ID)
		}
		known[k.ID] = true
	}
	ids := map[string]bool{}
	for _, e := range All() {
		ids[e.ID] = true
		if n := len(e.Concepts); n < 1 || n > 3 {
			t.Errorf("%s has %d concepts", e.ID, n)
		}
		seen := map[string]bool{}
		for _, k := range e.Concepts {
			if !known[k] || seen[k] {
				t.Errorf("%s: concept %q is unknown or named twice", e.ID, k)
			}
			seen[k] = true
		}
	}
	for _, course := range Load() {
		for id := range tags(course.ID) {
			if !ids[course.ID+"/"+id] {
				t.Errorf("tags/%s.json names %q, which does not exist", course.ID, id)
			}
		}
	}
	for _, x := range LoadExplainers() {
		if n := len(x.Concepts); n < 1 || n > 3 {
			t.Errorf("explainer %s has %d concepts", x.ID, n)
		}
		for _, k := range x.Concepts {
			if !known[k] {
				t.Errorf("explainer %s: concept %q is unknown", x.ID, k)
			}
		}
	}
	if tags("nothing") != nil {
		t.Error("a course without a tag file has tags")
	}
}

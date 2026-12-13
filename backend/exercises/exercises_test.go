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

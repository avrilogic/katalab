package catalogue

import (
	"slices"
	"strings"
	"testing"
)

// Every problem of the algorithms course and every lesson and task of system
// design is on the map, with its main concept in its own area (spec 008).
func TestAlgorithmsAndDesignOnTheMap(t *testing.T) {
	c := Embedded()
	area := map[string]string{}
	for _, k := range c.Concepts() {
		area[k.ID] = k.Area
	}
	count := map[string]int{}
	for _, e := range c.Exercises() {
		want := map[string]string{"algorithms": "algorithms", "system-design": "design"}[e.Course]
		if want == "" {
			continue
		}
		count[e.Course]++
		if len(e.Concepts) == 0 || len(e.Concepts) > 3 || area[e.Concepts[0]] != want {
			t.Errorf("%s: concepts %v", e.ID, e.Concepts)
		}
		if e.Language != "" || !e.NoReview || e.Minutes == 0 || len(c.Tags()[e.ID]) != len(e.Concepts) {
			t.Errorf("%s: %+v", e.ID, e)
		}
	}
	if count["algorithms"] != 150 || count["system-design"] != 15 {
		t.Errorf("counted %v", count)
	}
	for _, a := range []string{"algorithms", "design"} {
		if !slices.Contains(c.Areas(), a) {
			t.Errorf("no area %s", a)
		}
	}
}

// A run in one language counts for the problem; other exercises for
// themselves.
func TestCountsFor(t *testing.T) {
	c := Embedded()
	for in, want := range map[string]string{
		"algorithms/anagram-tags/rust":   "algorithms/anagram-tags",
		"algorithms/anagram-tags/python": "algorithms/anagram-tags",
		"algorithms/anagram-tags":        "algorithms/anagram-tags",
		"system-design/caching":          "system-design/caching",
	} {
		if got := c.CountsFor(in); got != want || !c.Exists(in) {
			t.Errorf("%s: %s, exists %v", in, got, c.Exists(in))
		}
	}
	for _, e := range c.Exercises() {
		if strings.HasPrefix(e.ID, "rustlings/") && c.CountsFor(e.ID) != e.ID {
			t.Errorf("%s counts for %s", e.ID, c.CountsFor(e.ID))
		}
	}
}

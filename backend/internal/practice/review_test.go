package practice

import (
	"slices"
	"strings"
	"testing"
	"time"

	"katalab/internal/kernel"
)

func review(h *history, exercise, forExercise string, at time.Time, passed bool) {
	k := ReviewFailed
	if passed {
		k = ReviewPassed
	}
	h.actions = append(h.actions, Action{At: at, Exercise: exercise, Kind: k, For: forExercise})
}

// The independent test of story 5.
func TestReviewSchedule(t *testing.T) {
	h := (&history{at: start}).add("r/life1", RunFailed, RunFailed, RunFailed, RunFailed, RunFailed, RunPassed).add("r/move1", RunPassed)
	solvedLife, solvedMove := h.actions[5].At, h.at
	r := Reviews(Facts{Actions: h.actions})
	// After five failed runs: due after a day, so it is there two days later.
	if got := r["r/life1"]; got.Step != 1 || !got.Due.Equal(solvedLife.Add(day)) {
		t.Errorf("life1: %+v", got)
	}
	// At once: about a week.
	if got := r["r/move1"]; got.Step != 3 || !got.Due.Equal(solvedMove.Add(7*day)) {
		t.Errorf("move1: %+v", got)
	}
	if due := Due(r, solvedMove.Add(2*day)); len(due) != 1 || due[0].Exercise != "r/life1" {
		t.Errorf("due after two days: %+v", due)
	}

	// Passed at the first run: about two to three weeks; then it fails: from the start.
	first := solvedMove.Add(7 * day)
	review(h, "r/move1", "r/move1", first, true)
	// A second run of the same review counts no more.
	review(h, "r/move1", "r/move1", first.Add(time.Minute), false)
	got := Reviews(Facts{Actions: h.actions})["r/move1"]
	if got.Step != 4 || !got.Due.Equal(first.Add(16*day)) || got.Passed != 1 || got.Failed != 0 {
		t.Errorf("after a passed review: %+v", got)
	}
	failed := first.Add(16 * day)
	review(h, "r/move2", "r/move1", failed, false)
	got = Reviews(Facts{Actions: h.actions})["r/move1"]
	if got.Step != 1 || !got.Due.Equal(failed.Add(day)) || got.Failed != 1 {
		t.Errorf("after a failed review on a sibling: %+v", got)
	}

	// A review long before it is due does not count.
	early := (&history{at: start}).add("r/var1", RunPassed)
	review(early, "r/var1", "r/var1", early.at.Add(2*day), true)
	if got := Reviews(Facts{Actions: early.actions})["r/var1"]; got.Passed != 0 || got.Step != 3 {
		t.Errorf("too early: %+v", got)
	}
	// Solved before attempts were counted: a week; other intervals from the admin.
	r = Reviews(Facts{Solved: map[string]time.Time{"r/var2": start}, Intervals: []int{2, 4, 8, 30}})
	if got := r["r/var2"]; got.Step != 3 || !got.Due.Equal(start.Add(8*day)) {
		t.Errorf("solved before: %+v", got)
	}
}

func TestReviewsCountForTheLevel(t *testing.T) {
	h := (&history{at: start}).add("r/move1", RunPassed)
	review(h, "r/move1", "r/move1", h.at.Add(7*day), false)
	tags := map[string][]Tag{"r/move1": {{"ownership", true}}}
	l := find(t, Map(Facts{Actions: h.actions, Tags: tags, Concepts: concepts}, h.at.Add(8*day)), "ownership")
	if l.Value != 0.5 || !has(l, "Passed 0 of 1 review.") || !l.LastPractice.Equal(h.at.Add(7*day)) {
		t.Errorf("%+v", l)
	}
}

// Story 5, scenarios 3 and 4: a sibling instead, and at most half the time.
func TestReviewsInTodaysList(t *testing.T) {
	h := (&history{at: start}).add("r/move1", RunPassed).add("r/move2", RunPassed).add("r/var1", RunPassed).add("r/var2", RunPassed)
	review(h, "r/move1", "r/move1", h.at.Add(7*day), true)
	now := h.at.Add(30 * day)
	// move3 was solved yesterday: not due, never reviewed, a sibling of move1.
	h.actions = append(h.actions, Action{At: now.Add(-day), Exercise: "r/move3", Kind: RunPassed})
	facts := Facts{Actions: h.actions, Concepts: named}
	solved := map[string]bool{"r/move1": true, "r/move2": true, "r/var1": true, "r/var2": true, "r/move3": true}
	p := Fresh()
	p.Language = Rust
	p.Importance = map[string]int{"memory": Very}
	c := Choice{Profile: p, Concepts: named, Exercises: shelf, Explainers: pages, Solved: solved, Reviews: Reviews(facts), Now: now, Levels: Map(facts, now)}
	all := Candidates(c)
	var reviews []Entry
	for _, e := range all {
		if e.Why == Again {
			reviews = append(reviews, e)
		}
	}
	if len(reviews) != 4 || reviews[0].Concepts[0] != "ownership" || all[0].Why != Again {
		t.Fatalf("reviews: %+v", reviews)
	}
	// move1 was reviewed before: a sibling comes, move2 would be its own.
	if i := slices.IndexFunc(reviews, func(e Entry) bool { return e.For == "r/move1" }); reviews[i].Target != "r/move3" || !strings.HasPrefix(reviews[i].Reason, "Instead of move1") {
		t.Errorf("sibling: %+v", reviews[i])
	}
	list := Pick(all, 20, nil)
	sum := 0
	for _, e := range list {
		if e.Why == Again {
			sum += e.Minutes
		}
	}
	if sum > 10 || sum == 0 {
		t.Errorf("reviews take %d of 20 minutes: %v", sum, targets(list))
	}
	// A review entry is done once a review was made after the list.
	d := NewDay("2026-12-17", list, 1, now)
	d.Tick(solved, []Action{{At: now.Add(time.Hour), Exercise: list[0].Target, Kind: ReviewFailed, For: list[0].For}})
	if got := d.Data().Entries; got[0].State != Done || slices.ContainsFunc(got[1:], func(e Entry) bool { return e.State == Done }) {
		t.Errorf("ticked: %+v", got)
	}
}

func TestIntervals(t *testing.T) {
	if CheckIntervals(DefaultIntervals) != nil {
		t.Error("the defaults")
	}
	for _, bad := range [][]int{{1}, {3, 2}, {0, 4}, {1, 400}, {1, 1}} {
		if err := CheckIntervals(bad); !kernel.Is(err, kernel.Invalid) {
			t.Errorf("%v: %v", bad, err)
		}
	}
}

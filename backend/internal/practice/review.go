package practice

import (
	"slices"
	"time"

	"katalab/internal/kernel"
)

// More kinds of actions, for reviews (story 5).
const (
	// ReviewPassed and ReviewFailed are review runs; Action.For names the
	// exercise the review counts for.
	ReviewPassed Kind = "review_passed"
	ReviewFailed Kind = "review_failed"
)

// DefaultIntervals are the days until the next review, one per step.
var DefaultIntervals = []int{1, 3, 7, 16, 35}

const day = 24 * time.Hour

// CheckIntervals refuses intervals that cannot be: 2 to 10 steps, rising,
// from 1 day to a year.
func CheckIntervals(list []int) error {
	if len(list) < 2 || len(list) > 10 {
		return kernel.Fail(kernel.Invalid, "give 2 to 10 intervals, not %d", len(list))
	}
	for i, n := range list {
		if n < 1 || n > 365 {
			return kernel.Fail(kernel.Invalid, "an interval is from 1 to 365 days, not %d", n)
		}
		if i > 0 && n <= list[i-1] {
			return kernel.Fail(kernel.Invalid, "each interval must be longer than the one before")
		}
	}
	return nil
}

// Review is where an exercise stands with its reviews.
type Review struct {
	Exercise string
	// Solved is when it was solved first.
	Solved time.Time
	// Step is from 1 to len(intervals); Due is when the next review is.
	Step int
	Due  time.Time
	// Passed and Failed count the decisive reviews.
	Passed, Failed int
	// Last is the last decisive review; zero if there was none.
	Last time.Time
}

// decisive is a review run that counts.
type decisive struct {
	at     time.Time
	passed bool
}

// Reviews returns, for every solved exercise, when its next review is due.
// Only the first review run after a review fell due decides; it may come up
// to a day early, as days begin at different hours in different places.
func Reviews(f Facts) map[string]Review {
	out := map[string]Review{}
	for e, r := range schedule(f) {
		out[e] = r.Review
	}
	return out
}

type scheduled struct {
	Review
	decisive []decisive
}

func schedule(f Facts) map[string]scheduled {
	intervals := f.Intervals
	if len(intervals) == 0 {
		intervals = DefaultIntervals
	}
	type solve struct {
		runs, attempts int
		helped         bool
		at             time.Time
	}
	solves := map[string]*solve{}
	reviews := map[string][]Action{}
	for _, a := range f.Actions {
		switch a.Kind {
		case ReviewPassed, ReviewFailed:
			reviews[a.For] = append(reviews[a.For], a)
			continue
		case Reset:
			continue
		}
		s := solves[a.Exercise]
		if s == nil {
			s = &solve{}
			solves[a.Exercise] = s
		}
		if s.attempts > 0 {
			continue
		}
		switch a.Kind {
		case RunFailed:
			s.runs++
		case RunPassed:
			s.runs++
			s.attempts, s.at = s.runs, a.At
		case TooEasy:
			s.attempts, s.at = 1, a.At
		case Hint, Tutor:
			s.helped = true
		}
	}
	step := func(n int) time.Duration { return time.Duration(intervals[n-1]) * day }
	out := map[string]scheduled{}
	add := func(e string, r Review) {
		x := scheduled{Review: r}
		for _, a := range reviews[e] {
			if a.At.Before(x.Due.Add(-day)) || (!x.Last.IsZero() && a.At.Before(x.Last.Add(12*time.Hour))) {
				continue
			}
			passed := a.Kind == ReviewPassed
			if passed {
				x.Passed++
				x.Step = min(x.Step+1, len(intervals))
			} else {
				x.Failed++
				x.Step = 1
			}
			x.Last, x.Due = a.At, a.At.Add(step(x.Step))
			x.decisive = append(x.decisive, decisive{a.At, passed})
		}
		out[e] = x
	}
	for e, s := range solves {
		if s.attempts == 0 {
			continue
		}
		n := 3
		switch {
		case s.attempts >= 3 || s.helped:
			n = 1
		case s.attempts == 2:
			n = 2
		}
		n = min(n, len(intervals))
		add(e, Review{Exercise: e, Solved: s.at, Step: n, Due: s.at.Add(step(n))})
	}
	for e, at := range f.Solved {
		if _, ok := out[e]; !ok {
			n := min(3, len(intervals))
			add(e, Review{Exercise: e, Solved: at, Step: n, Due: at.Add(step(n))})
		}
	}
	return out
}

// Due returns the reviews that are due, in no particular order.
func Due(reviews map[string]Review, now time.Time) []Review {
	var list []Review
	for _, r := range reviews {
		if !r.Due.After(now) {
			list = append(list, r)
		}
	}
	slices.SortFunc(list, func(a, b Review) int { return a.Due.Compare(b.Due) })
	return list
}

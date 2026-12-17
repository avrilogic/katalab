// Package practice is the concept map: what a member did, and how well they
// master each concept because of it. Levels are never stored; Map computes
// them from the actions every time (specs/008-for-you).
package practice

import (
	"cmp"
	"fmt"
	"slices"
	"time"
)

// Kind of an action.
type Kind string

// The kinds.
const (
	RunPassed Kind = "run_passed"
	RunFailed Kind = "run_failed"
	// Hint: the hint of an exercise was opened.
	Hint Kind = "hint"
	// Tutor: a question to the tutor about an exercise was paid for.
	Tutor Kind = "tutor"
	// Reset lets a concept, or with none the whole map, start again.
	Reset Kind = "reset"
	// TooEasy: the member said an exercise of today's list was too easy. It
	// counts like a solution at the first try.
	TooEasy Kind = "too_easy"
)

// Action is one thing a member did.
type Action struct {
	At       time.Time
	Exercise string
	Kind     Kind
	// Concept of a reset; empty for the whole map.
	Concept string
	// For of a review: the exercise it counts for.
	For string
}

// Concept is what the rules need of one.
type Concept struct{ ID, Name, Area string }

// Tag says that an exercise trains a concept.
type Tag struct {
	Concept string
	Main    bool
}

// Step is a level in words.
type Step string

// The steps.
const (
	New      Step = "new"
	Learning Step = "learning"
	Solid    Step = "solid"
	Mastered Step = "mastered"
)

// Certainty is how sure the map is about a level.
type Certainty string

// The certainties.
const (
	Low    Certainty = "low"
	Medium Certainty = "medium"
	High   Certainty = "high"
)

// Level is where a member stands with a concept.
type Level struct {
	Concept   string
	Step      Step
	Certainty Certainty
	// Value is from 0 to 1, forgetting included.
	Value        float64
	LastPractice time.Time
	Fading       bool
	// Reasons say in plain sentences what led to the level.
	Reasons []string
}

// Facts are everything the rule looks at.
type Facts struct {
	// Actions in the order of time.
	Actions []Action
	// Solved is when each solved exercise was solved first. An exercise
	// solved without a recorded run was solved before attempts were counted.
	Solved map[string]time.Time
	// Tags of each exercise.
	Tags map[string][]Tag
	// Concepts in their order.
	Concepts []Concept
	// Intervals of the reviews in days; DefaultIntervals if empty.
	Intervals []int
}

// The numbers of the rule; plan.md explains them.
const (
	fadeAfter  = 21 * 24 * time.Hour
	fadeMonth  = 0.2
	fadeMost   = 0.4
	solidFrom  = 0.6
	masterFrom = 0.85
	mediumFrom = 1.5
	highFrom   = 3
)

// outcome is what happened on one exercise since the last reset of a concept.
type outcome struct {
	runs, fails int
	// attempts is the run that solved it; 0 if none did.
	attempts int
	// earlier: solved before attempts were counted.
	earlier     bool
	tooEasy     bool
	hint        bool
	tutor       int
	last        time.Time
	touched     bool
	scoredValue float64
	weight      float64
	// Decisive reviews and what one of them weighs here.
	reviewsPassed, reviewsFailed int
	reviewWeight                 float64
}

func (o *outcome) score() {
	switch {
	case o.earlier:
		o.scoredValue, o.weight = 0.7, 0.5
	case o.attempts > 0:
		o.scoredValue = max(0.3, 1-0.15*float64(o.attempts-1))
		if o.hint {
			o.scoredValue -= 0.15
		}
		o.scoredValue -= min(0.3, 0.1*float64(o.tutor))
		o.scoredValue, o.weight = max(0, o.scoredValue), 1
	case o.fails > 0:
		o.scoredValue, o.weight = 0, float64(min(o.fails, 3))/3
	}
}

// Map returns the level of every concept that was touched since its last
// reset, in the order of the concepts. The same facts and the same now give
// the same map.
func Map(f Facts, now time.Time) []Level {
	var all time.Time
	since := map[string]time.Time{}
	passed := map[string]bool{}
	for _, a := range f.Actions {
		switch {
		case a.Kind == Reset && a.Concept == "":
			all = a.At
		case a.Kind == Reset:
			since[a.Concept] = a.At
		case a.Kind == RunPassed || a.Kind == TooEasy:
			passed[a.Exercise] = true
		}
	}
	tagged := map[string][]string{}
	main := map[[2]string]bool{}
	for e, tags := range f.Tags {
		for _, t := range tags {
			tagged[t.Concept] = append(tagged[t.Concept], e)
			main[[2]string{e, t.Concept}] = t.Main
		}
	}
	sched := schedule(f)
	byExercise := map[string][]Action{}
	for _, a := range f.Actions {
		if a.Kind != Reset && a.Kind != ReviewPassed && a.Kind != ReviewFailed {
			byExercise[a.Exercise] = append(byExercise[a.Exercise], a)
		}
	}

	var levels []Level
	for _, c := range f.Concepts {
		from := all
		if t := since[c.ID]; t.After(from) {
			from = t
		}
		exercises := tagged[c.ID]
		slices.Sort(exercises)
		var list []outcome
		for _, e := range exercises {
			o := outcome{}
			if at, ok := f.Solved[e]; ok && !passed[e] && at.After(from) {
				o.earlier, o.touched, o.last = true, true, at
			}
			for _, a := range byExercise[e] {
				if !a.At.After(from) {
					continue
				}
				o.touched, o.last = true, a.At
				if o.earlier || o.attempts > 0 {
					continue
				}
				switch a.Kind {
				case RunFailed:
					o.runs++
					o.fails++
				case RunPassed:
					o.runs++
					o.attempts = o.runs
				case Hint:
					o.hint = true
				case Tutor:
					o.tutor++
				case TooEasy:
					o.attempts, o.tooEasy = 1, true
				}
			}
			for _, d := range sched[e].decisive {
				if !d.at.After(from) {
					continue
				}
				o.touched = true
				if d.at.After(o.last) {
					o.last = d.at
				}
				if d.passed {
					o.reviewsPassed++
				} else {
					o.reviewsFailed++
				}
			}
			if !o.touched {
				continue
			}
			o.score()
			o.reviewWeight = 1
			if !main[[2]string{e, c.ID}] {
				o.weight /= 2
				o.reviewWeight = 0.5
			}
			list = append(list, o)
		}
		if len(list) > 0 {
			levels = append(levels, level(c.ID, list, from, now))
		}
	}
	return levels
}

func level(concept string, list []outcome, reset, now time.Time) Level {
	l := Level{Concept: concept}
	var sum, weight float64
	evidence := 0
	for _, o := range list {
		sum += o.scoredValue*o.weight + float64(o.reviewsPassed)*o.reviewWeight
		weight += o.weight + float64(o.reviewsPassed+o.reviewsFailed)*o.reviewWeight
		if o.weight > 0 {
			evidence++
		}
		if o.last.After(l.LastPractice) {
			l.LastPractice = o.last
		}
	}
	if weight > 0 {
		l.Value = sum / weight
	}
	switch {
	case weight >= highFrom:
		l.Certainty = High
	case weight >= mediumFrom:
		l.Certainty = Medium
	default:
		l.Certainty = Low
	}
	idle := now.Sub(l.LastPractice)
	if idle >= fadeAfter {
		l.Fading = true
		months := float64(idle-fadeAfter) / float64(30*24*time.Hour)
		l.Value *= 1 - min(fadeMost, fadeMonth*months)
	}
	switch {
	case weight == 0:
		l.Step = New
	case l.Value < solidFrom:
		l.Step = Learning
	case l.Value < masterFrom || l.Certainty != High:
		l.Step = Solid
	default:
		l.Step = Mastered
	}
	l.Reasons = reasons(list, evidence, l, reset, now)
	return l
}

func reasons(list []outcome, evidence int, l Level, reset, now time.Time) []string {
	var solved, first, slow, unsolved, fails, earlier, hints, tutor, easy, passed, reviewed int
	for _, o := range list {
		passed += o.reviewsPassed
		reviewed += o.reviewsPassed + o.reviewsFailed
		switch {
		case o.tooEasy:
			easy++
		case o.earlier:
			earlier++
		case o.attempts > 0:
			solved++
			if o.attempts == 1 {
				first++
			}
			if o.attempts >= 3 {
				slow++
			}
		case o.fails > 0:
			unsolved++
			fails += o.fails
		}
		if o.hint {
			hints++
		}
		tutor += o.tutor
	}
	var r []string
	if solved > 0 {
		r = append(r, fmt.Sprintf("Solved %d of %d at the first try.", first, solved))
	}
	if slow > 0 {
		r = append(r, fmt.Sprintf("Needed three runs or more on %s.", count(slow, "exercise")))
	}
	if unsolved > 0 {
		r = append(r, fmt.Sprintf("Not solved yet: %s, after %s.", count(unsolved, "exercise"), count(fails, "failed run")))
	}
	if easy > 0 {
		if easy == 1 {
			r = append(r, "Said 1 exercise was too easy.")
		} else {
			r = append(r, fmt.Sprintf("Said %d exercises were too easy.", easy))
		}
	}
	if earlier > 0 {
		r = append(r, fmt.Sprintf("Solved %d before KataLab counted attempts.", earlier))
	}
	if reviewed > 0 {
		r = append(r, fmt.Sprintf("Passed %d of %s.", passed, count(reviewed, "review")))
	}
	if hints > 0 {
		r = append(r, fmt.Sprintf("Opened the hint on %s.", count(hints, "exercise")))
	}
	if tutor > 0 {
		r = append(r, fmt.Sprintf("Asked the tutor %s before solving.", times(tutor)))
	}
	switch {
	case l.Step == New:
		r = append(r, "Opened, but not run yet.")
	case evidence == 1:
		r = append(r, "Only one exercise so far, so this is not certain yet.")
	case l.Certainty == Low:
		r = append(r, "Little practice so far, so this is not certain yet.")
	}
	if l.Fading {
		r = append(r, fmt.Sprintf("Last practice %s: it is fading.", ago(l.LastPractice, now)))
	}
	if !reset.IsZero() {
		r = append(r, fmt.Sprintf("Started again %s.", ago(reset, now)))
	}
	return r
}

func count(n int, thing string) string {
	if n == 1 {
		return "1 " + thing
	}
	return fmt.Sprintf("%d %ss", n, thing)
}

func times(n int) string {
	switch n {
	case 1:
		return "once"
	case 2:
		return "twice"
	}
	return fmt.Sprintf("%d times", n)
}

func ago(t, now time.Time) string {
	switch days := int(now.Sub(t).Hours() / 24); days {
	case 0:
		return "today"
	case 1:
		return "yesterday"
	default:
		return fmt.Sprintf("%d days ago", days)
	}
}

// Importance of an area, from 0 (not at all) to 4 (very). Middle is the
// default until the profile sets it.
const Middle = 2

// Gains returns up to three concepts where the gap between importance and
// level is largest, the largest first. Only touched concepts count, and none
// of an area that does not matter at all.
func Gains(levels []Level, concepts []Concept, importance map[string]int) []string {
	area, order := map[string]string{}, map[string]int{}
	for i, c := range concepts {
		area[c.ID], order[c.ID] = c.Area, i
	}
	type gap struct {
		concept string
		size    float64
	}
	var gaps []gap
	for _, l := range levels {
		imp, ok := importance[area[l.Concept]]
		if !ok {
			imp = Middle
		}
		if imp == 0 {
			continue
		}
		if g := float64(imp)/4 - l.Value; g > 0 {
			gaps = append(gaps, gap{l.Concept, g})
		}
	}
	slices.SortStableFunc(gaps, func(a, b gap) int {
		if c := cmp.Compare(b.size, a.size); c != 0 {
			return c
		}
		return cmp.Compare(order[a.concept], order[b.concept])
	})
	var out []string
	for _, g := range gaps[:min(3, len(gaps))] {
		out = append(out, g.concept)
	}
	return out
}

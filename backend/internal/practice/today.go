package practice

import (
	"cmp"
	"fmt"
	"slices"
	"strings"
	"time"
)

// Exercise is what the list needs of one.
type Exercise struct {
	ID, Name, Course, CourseName string
	Language                     Language
	// Language is empty where any language does: problems and system design.
	// Quiz exercises take longer.
	Quiz bool
	// Minutes overrides the usual estimate where it is not 0.
	Minutes int
	// NoReview keeps it out of reviews: only exercises in one language have
	// a review mode so far.
	NoReview bool
	// Concepts, the main one first.
	Concepts []string
}

// Explainer is a page of the web app and the concepts it explains.
type Explainer struct {
	ID       string
	Concepts []string
}

// EntryKind is what an entry leads to.
type EntryKind string

// The kinds of entries.
const (
	ExerciseEntry  EntryKind = "exercise"
	ExplainerEntry EntryKind = "explainer"
)

// Why an entry is on the list.
type Why string

// The reasons for an entry.
const (
	Start   Why = "start"
	Path    Why = "path"
	Gap     Why = "gap"
	Explain Why = "explain"
	Stretch Why = "stretch"
	More    Why = "more"
	Again   Why = "review"
)

// State of an entry.
type State string

// The states of an entry.
const (
	Open   State = "open"
	Done   State = "done"
	NotNow State = "not_now"
	Easy   State = "too_easy"
)

// Entry is one line of today's list.
type Entry struct {
	Kind     EntryKind
	Target   string
	Why      Why
	Reason   string
	Concepts []string
	Minutes  int
	State    State
	// For of a review: the exercise it counts for.
	For string
}

// The minutes an entry is estimated at.
const (
	exerciseMinutes  = 4
	quizMinutes      = 10
	explainerMinutes = 6
	// fewest and most entries of a list.
	fewest = 3
	most   = 6
)

// Choice is everything the list is chosen from.
type Choice struct {
	Profile  Profile
	Levels   []Level
	Concepts []Concept
	// Exercises in the order of their courses.
	Exercises  []Exercise
	Explainers []Explainer
	Solved     map[string]bool
	// Reviews of the solved exercises, and now to tell which are due.
	Reviews map[string]Review
	Now     time.Time
}

func (c Choice) area(concept string) string {
	i := slices.IndexFunc(c.Concepts, func(k Concept) bool { return k.ID == concept })
	if i < 0 {
		return ""
	}
	return c.Concepts[i].Area
}

func (c Choice) name(concept string) string {
	i := slices.IndexFunc(c.Concepts, func(k Concept) bool { return k.ID == concept })
	if i < 0 {
		return concept
	}
	return c.Concepts[i].Name
}

// matters tells whether the main concept of a list of concepts is in an area
// that matters at all.
func (c Choice) matters(concepts []string) bool {
	return len(concepts) > 0 && c.Profile.Of(c.area(concepts[0])) > 0
}

// fits: in the chosen language, or in any.
func (c Choice) fits(e Exercise) bool {
	return e.Language == "" || c.Profile.Language == Both || c.Profile.Language == e.Language
}

// open: unsolved, in the chosen language, of an area that matters.
func (c Choice) open(e Exercise) bool {
	return !c.Solved[e.ID] && c.fits(e) && c.matters(e.Concepts)
}

func (c Choice) courses() []string {
	var list []string
	for _, e := range c.Exercises {
		if !slices.Contains(list, e.Course) && c.fits(e) {
			list = append(list, e.Course)
		}
	}
	return list
}

func exercise(e Exercise, why Why, reason string) Entry {
	m := exerciseMinutes
	if e.Quiz {
		m = quizMinutes
	}
	if e.Minutes > 0 {
		m = e.Minutes
	}
	return Entry{Kind: ExerciseEntry, Target: e.ID, Why: why, Reason: reason, Concepts: e.Concepts, Minutes: m, State: Open}
}

func explainer(x Explainer, why Why, reason string) Entry {
	return Entry{Kind: ExplainerEntry, Target: x.ID, Why: why, Reason: reason, Concepts: x.Concepts, Minutes: explainerMinutes, State: Open}
}

// Candidates returns every entry that could be on today's list, the most
// fitting first, each target once (FR-008).
func Candidates(c Choice) []Entry {
	var list []Entry
	seen := map[string]bool{}
	add := func(e Entry) {
		if !seen[e.Target] {
			seen[e.Target] = true
			list = append(list, e)
		}
	}
	courses := c.courses()

	// Due reviews first: the most important area, then the longest due.
	for _, e := range c.due() {
		add(e)
	}

	// Nothing known yet: the first exercises and one explainer about them.
	known := len(c.Levels) > 0 || slices.ContainsFunc(c.Exercises, func(e Exercise) bool { return c.Solved[e.ID] })
	if !known {
		// The courses of the chosen language first, those in any language
		// after them; each group takes turns.
		var groups [2][][]Exercise
		for _, course := range courses {
			var some []Exercise
			neutral := false
			for _, e := range c.Exercises {
				if e.Course == course && c.open(e) && len(some) < most {
					some = append(some, e)
					neutral = e.Language == ""
				}
			}
			if neutral {
				groups[1] = append(groups[1], some)
			} else {
				groups[0] = append(groups[0], some)
			}
		}
		explained := false
		for _, firsts := range groups {
			for i := range most {
				for _, some := range firsts {
					if i < len(some) {
						add(exercise(some[i], Start, "A good place to start in "+some[i].CourseName+"."))
					}
				}
				if !explained && len(list) > 0 {
					if x, ok := c.explainerFor(slices.Concat(firsts...)); ok {
						add(explainer(x, Start, "A first look at "+strings.ToLower(c.name(x.Concepts[0]))+", with something to try out."))
					}
					explained = true
				}
			}
		}
		if !explained {
			if x, ok := c.explainerFor(nil); ok {
				add(explainer(x, Start, "A first look at "+strings.ToLower(c.name(x.Concepts[0]))+", with something to try out."))
			}
		}
		return list
	}

	// The next step of each course.
	next := map[string][]Exercise{}
	for _, course := range courses {
		last := -1
		var mine []Exercise
		for _, e := range c.Exercises {
			if e.Course == course {
				if c.Solved[e.ID] {
					last = len(mine)
				}
				mine = append(mine, e)
			}
		}
		for i := range mine {
			if e := mine[(last+1+i)%len(mine)]; c.open(e) {
				next[course] = append(next[course], e)
			}
		}
		if len(next[course]) > 0 {
			e := next[course][0]
			add(exercise(e, Path, "The next step in "+e.CourseName+"."))
		}
	}

	importance := map[string]int{}
	for _, k := range c.Concepts {
		importance[k.Area] = c.Profile.Of(k.Area)
	}
	// Where the member can gain most.
	for _, concept := range Gains(c.Levels, c.Concepts, importance) {
		if e, ok := c.first(concept, false); ok {
			add(exercise(e, Gap, c.name(concept)+" is where you can gain most. "+c.why(concept)))
		}
	}
	// An explainer about the weakest concept that matters.
	weak := slices.Clone(c.Levels)
	slices.SortStableFunc(weak, func(a, b Level) int { return cmp.Compare(a.Value, b.Value) })
	for _, l := range weak {
		if l.Step != New && l.Step != Learning || c.Profile.Of(c.area(l.Concept)) == 0 {
			continue
		}
		if x, ok := c.explainerAbout(l.Concept, seen); ok {
			add(explainer(x, Explain, c.name(l.Concept)+" is still weak; this page shows it step by step."))
			break
		}
	}
	// A step beyond: the furthest exercise of a concept the member is solid in.
	strong := slices.Clone(c.Levels)
	slices.SortStableFunc(strong, func(a, b Level) int {
		if d := cmp.Compare(c.Profile.Of(c.area(b.Concept)), c.Profile.Of(c.area(a.Concept))); d != 0 {
			return d
		}
		return cmp.Compare(b.Value, a.Value)
	})
	for _, l := range strong {
		if l.Step != Solid && l.Step != Mastered || c.Profile.Of(c.area(l.Concept)) == 0 {
			continue
		}
		if e, ok := c.first(l.Concept, true); ok && !seen[e.ID] && e.Concepts[0] == l.Concept {
			add(exercise(e, Stretch, "You are solid in "+strings.ToLower(c.name(l.Concept))+"; this one goes further."))
			break
		}
	}
	// Then further along each course.
	for i := 1; i < most; i++ {
		for _, course := range courses {
			if i < len(next[course]) {
				e := next[course][i]
				add(exercise(e, Path, "Further along in "+e.CourseName+"."))
			}
		}
	}
	return list
}

// due returns the review entries of today.
func (c Choice) due() []Entry {
	byID := map[string]Exercise{}
	for _, e := range c.Exercises {
		byID[e.ID] = e
	}
	list := Due(c.Reviews, c.Now)
	list = slices.DeleteFunc(list, func(r Review) bool {
		e, ok := byID[r.Exercise]
		return !ok || e.NoReview || len(e.Concepts) == 0 || c.Profile.Of(c.area(e.Concepts[0])) == 0 || !c.fits(e)
	})
	slices.SortStableFunc(list, func(a, b Review) int {
		return cmp.Compare(c.Profile.Of(c.area(byID[b.Exercise].Concepts[0])), c.Profile.Of(c.area(byID[a.Exercise].Concepts[0])))
	})
	var out []Entry
	used := map[string]bool{}
	for _, r := range list {
		e := byID[r.Exercise]
		if e.Name == "" {
			e.Name = e.ID[strings.LastIndex(e.ID, "/")+1:]
		}
		since := r.Solved
		if !r.Last.IsZero() {
			since = r.Last
		}
		entry := exercise(e, Again, fmt.Sprintf("You solved %s %s; time to see whether it stays.", e.Name, ago(since, c.Now)))
		// Once it was reviewed itself, a sibling of the same concept may come
		// instead, so that nobody learns one answer by heart.
		if r.Passed+r.Failed > 0 {
			for _, s := range c.Exercises {
				sr, solved := c.Reviews[s.ID]
				if s.ID != e.ID && !s.NoReview && solved && !used[s.ID] && sr.Passed+sr.Failed == 0 && sr.Due.After(c.Now) &&
					len(s.Concepts) > 0 && s.Concepts[0] == e.Concepts[0] && s.Language == e.Language {
					entry = exercise(s, Again, fmt.Sprintf("Instead of %s once more, another one on %s.", e.Name, strings.ToLower(c.name(e.Concepts[0]))))
					break
				}
			}
		}
		entry.For = e.ID
		used[entry.Target] = true
		out = append(out, entry)
	}
	return out
}

// why is the first reason of a concept's level, or nothing.
func (c Choice) why(concept string) string {
	for _, l := range c.Levels {
		if l.Concept == concept && len(l.Reasons) > 0 {
			return l.Reasons[0]
		}
	}
	return ""
}

// first returns the first open exercise of a concept, preferring those where
// it is the main one; with last, the furthest.
func (c Choice) first(concept string, last bool) (Exercise, bool) {
	list := c.Exercises
	if last {
		list = slices.Clone(list)
		slices.Reverse(list)
	}
	for _, main := range []bool{true, false} {
		for _, e := range list {
			if c.open(e) && slices.Contains(e.Concepts, concept) && (e.Concepts[0] == concept) == main {
				return e, true
			}
		}
	}
	return Exercise{}, false
}

// explainerAbout returns an explainer of a concept that is not on the list,
// one about it first.
func (c Choice) explainerAbout(concept string, seen map[string]bool) (Explainer, bool) {
	for _, main := range []bool{true, false} {
		for _, x := range c.Explainers {
			if !seen[x.ID] && c.matters(x.Concepts) && slices.Contains(x.Concepts, concept) && (x.Concepts[0] == concept) == main {
				return x, true
			}
		}
	}
	return Explainer{}, false
}

// explainerFor returns an explainer about the concepts of the exercises, or
// the first one that matters.
func (c Choice) explainerFor(exercises []Exercise) (Explainer, bool) {
	for _, e := range exercises {
		for _, k := range e.Concepts {
			if x, ok := c.explainerAbout(k, nil); ok {
				return x, true
			}
		}
	}
	for _, x := range c.Explainers {
		if c.matters(x.Concepts) {
			return x, true
		}
	}
	return Explainer{}, false
}

// Next returns the first candidate that is not on the list.
func Next(candidates []Entry, have []Entry) (Entry, bool) {
	for _, e := range candidates {
		if !slices.ContainsFunc(have, func(h Entry) bool { return h.Target == e.Target }) {
			return e, true
		}
	}
	return Entry{}, false
}

// Pick takes candidates for a list that already has some entries: while it
// has fewer than three, or while they fit into the minutes, at most six. So
// the sum stays within one entry of the minutes (FR-010).
func Pick(candidates []Entry, minutes int, have []Entry) []Entry {
	taken := map[string]bool{}
	count, sum, reviews := 0, 0, 0
	for _, e := range have {
		taken[e.Target] = true
		if e.State == Open || e.State == Done {
			count++
			sum += e.Minutes
			if e.Why == Again {
				reviews += e.Minutes
			}
		}
	}
	var out []Entry
	for _, e := range candidates {
		if count >= most {
			break
		}
		if taken[e.Target] || (count >= fewest && sum+e.Minutes > minutes) {
			continue
		}
		// Reviews take half of the time at most (story 5, scenario 4).
		if e.Why == Again && reviews+e.Minutes > max(minutes/2, exerciseMinutes) {
			continue
		}
		taken[e.Target] = true
		out = append(out, e)
		count++
		sum += e.Minutes
		if e.Why == Again {
			reviews += e.Minutes
		}
	}
	return out
}

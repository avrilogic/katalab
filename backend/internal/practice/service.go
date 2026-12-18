package practice

import (
	"context"
	"fmt"
	"slices"
	"strings"
	"time"

	"katalab/internal/kernel"
)

// Service holds the use cases of the concept map.
type Service struct {
	Store     Store
	Catalogue Catalogue
	Progress  Progress
	Now       kernel.Clock
}

// record keeps an action of a member; guests leave nothing.
func (s *Service) record(ctx context.Context, actor kernel.Actor, a Action) error {
	if actor.Guest {
		return nil
	}
	a.At = s.Now()
	return s.Store.Record(ctx, actor, a)
}

// Ran notes a finished run.
func (s *Service) Ran(ctx context.Context, actor kernel.Actor, exercise string, passed bool) error {
	kind := RunFailed
	if passed {
		kind = RunPassed
	}
	return s.record(ctx, actor, Action{Exercise: exercise, Kind: kind})
}

// Asked notes a question to the tutor that was paid for.
func (s *Service) Asked(ctx context.Context, actor kernel.Actor, exercise string) error {
	return s.record(ctx, actor, Action{Exercise: exercise, Kind: Tutor})
}

// Hinted notes that the hint of an exercise was opened.
func (s *Service) Hinted(ctx context.Context, actor kernel.Actor, exercise string) error {
	if !s.Catalogue.Exists(exercise) {
		return kernel.Fail(kernel.NotFound, "there is no exercise %q", exercise)
	}
	return s.record(ctx, actor, Action{Exercise: exercise, Kind: Hint})
}

// Reset lets a concept, or with "" the whole map, start again.
func (s *Service) Reset(ctx context.Context, actor kernel.Actor, concept string) error {
	if concept != "" && !slices.ContainsFunc(s.Catalogue.Concepts(), func(c Concept) bool { return c.ID == concept }) {
		return kernel.Fail(kernel.NotFound, "there is no concept %q", concept)
	}
	return s.record(ctx, actor, Action{Kind: Reset, Concept: concept})
}

// counted moves actions and solutions to the exercises they count for: a
// problem solved in two languages is one problem, solved when it was solved
// first. The stored actions keep what was run.
func (s *Service) counted(actions []Action, solved map[string]time.Time) ([]Action, map[string]time.Time) {
	out := make([]Action, len(actions))
	for i, a := range actions {
		if a.Exercise != "" {
			a.Exercise = s.Catalogue.CountsFor(a.Exercise)
		}
		if a.For != "" {
			a.For = s.Catalogue.CountsFor(a.For)
		}
		out[i] = a
	}
	at := make(map[string]time.Time, len(solved))
	for id, t := range solved {
		id = s.Catalogue.CountsFor(id)
		if old, ok := at[id]; !ok || t.Before(old) {
			at[id] = t
		}
	}
	return out, at
}

// Overview is the concept map of a member.
type Overview struct {
	Levels []Level
	// Gains are where the member can gain most.
	Gains []string
}

// Map returns the concept map of the actor.
func (s *Service) Map(ctx context.Context, actor kernel.Actor) (Overview, error) {
	if actor.Guest {
		return Overview{}, kernel.Fail(kernel.Unauthenticated, "the concept map is for members; please sign in")
	}
	actions, err := s.Store.Actions(ctx, actor)
	if err != nil {
		return Overview{}, err
	}
	solved, err := s.Progress.Solved(ctx, actor)
	if err != nil {
		return Overview{}, err
	}
	profile, err := s.Store.Profile(ctx, actor)
	if err != nil {
		return Overview{}, err
	}
	intervals, err := s.Store.Intervals(ctx)
	if err != nil {
		return Overview{}, err
	}
	concepts := s.Catalogue.Concepts()
	actions, solved = s.counted(actions, solved)
	levels := Map(Facts{Actions: actions, Solved: solved, Tags: s.Catalogue.Tags(), Concepts: concepts, Intervals: intervals}, s.Now())
	return Overview{Levels: levels, Gains: Gains(levels, concepts, profile.Importance)}, nil
}

// Profile returns what matters to the actor.
func (s *Service) Profile(ctx context.Context, actor kernel.Actor) (Profile, error) {
	if actor.Guest {
		return Profile{}, kernel.Fail(kernel.Unauthenticated, "the profile is for members; please sign in")
	}
	return s.Store.Profile(ctx, actor)
}

// SaveProfile keeps a profile; p.Version is the one it is based on.
func (s *Service) SaveProfile(ctx context.Context, actor kernel.Actor, p Profile) (int64, error) {
	if actor.Guest {
		return 0, kernel.Fail(kernel.Unauthenticated, "the profile is for members; please sign in")
	}
	if err := p.Check(s.Catalogue.Areas()); err != nil {
		return 0, err
	}
	return s.Store.SaveProfile(ctx, actor, p)
}

// Listed is a day's list with what it was sized for.
type Listed struct {
	Day     *Day
	Minutes int
	// Streak is 0 when the member has switched it off.
	Streak    int
	DoneToday bool
}

// choice gathers what a list is chosen from, with the actions it came from.
func (s *Service) choice(ctx context.Context, actor kernel.Actor) (Choice, []Action, error) {
	actions, err := s.Store.Actions(ctx, actor)
	if err != nil {
		return Choice{}, nil, err
	}
	at, err := s.Progress.Solved(ctx, actor)
	if err != nil {
		return Choice{}, nil, err
	}
	profile, err := s.Store.Profile(ctx, actor)
	if err != nil {
		return Choice{}, nil, err
	}
	intervals, err := s.Store.Intervals(ctx)
	if err != nil {
		return Choice{}, nil, err
	}
	concepts := s.Catalogue.Concepts()
	actions, at = s.counted(actions, at)
	solved := make(map[string]bool, len(at))
	for id := range at {
		solved[id] = true
	}
	facts := Facts{Actions: actions, Solved: at, Tags: s.Catalogue.Tags(), Concepts: concepts, Intervals: intervals}
	return Choice{
		Profile: profile, Concepts: concepts, Exercises: s.Catalogue.Exercises(), Explainers: s.Catalogue.Explainers(), Solved: solved,
		Levels: Map(facts, s.Now()), Reviews: Reviews(facts), Now: s.Now(),
	}, actions, nil
}

// Today returns the actor's list of a day: chosen at the first look, then
// the same until the profile changes (FR-009).
func (s *Service) Today(ctx context.Context, actor kernel.Actor, day string) (Listed, error) {
	if actor.Guest {
		return Listed{}, kernel.Fail(kernel.Unauthenticated, "For You is for members; please sign in")
	}
	if err := CheckDay(day, s.Now()); err != nil {
		return Listed{}, err
	}
	// Another device may make the same list at the same moment; then its
	// list is read.
	for try := 0; ; try++ {
		c, actions, err := s.choice(ctx, actor)
		if err != nil {
			return Listed{}, err
		}
		d, err := s.Store.Day(ctx, actor, day)
		if err != nil {
			return Listed{}, err
		}
		if d == nil {
			d = NewDay(day, Pick(Candidates(c), c.Profile.Minutes, nil), c.Profile.Key(), s.Now())
		} else {
			d.Tick(c.Solved, actions)
			if d.Stale(c.Profile.Key()) {
				d.Refresh(Pick(Candidates(c), c.Profile.Minutes, d.Kept()), c.Profile.Key())
			}
		}
		if d.Changed() {
			d, err = s.Store.SaveDay(ctx, actor, d)
		}
		if !kernel.Is(err, kernel.Conflict) || try == 4 {
			if err != nil {
				return Listed{}, err
			}
			l := Listed{Day: d, Minutes: c.Profile.Minutes, DoneToday: d.Finished()}
			if c.Profile.Streak {
				l.Streak, err = s.streak(ctx, actor, d)
			}
			return l, err
		}
	}
}

// streak counts the days in a row with the list done, today's included.
func (s *Service) streak(ctx context.Context, actor kernel.Actor, today *Day) (int, error) {
	days, err := s.Store.Days(ctx, actor)
	if err != nil {
		return 0, err
	}
	done := map[string]bool{}
	for _, d := range days {
		done[d.Day] = RestoreDay(d).Finished()
	}
	done[today.Data().Day] = today.Finished()
	return Streak(done, today.Data().Day), nil
}

// ChangeEntry takes entry i of a day's list off it, or ticks it as done.
// "Too easy" also counts for the concepts of the exercise.
func (s *Service) ChangeEntry(ctx context.Context, actor kernel.Actor, day string, i int, to State, version int64) (Listed, error) {
	l, err := s.Today(ctx, actor, day)
	if err != nil {
		return Listed{}, err
	}
	if err := l.Day.Change(i, to, version); err != nil {
		return Listed{}, err
	}
	if l.Day, err = s.Store.SaveDay(ctx, actor, l.Day); err != nil {
		return Listed{}, err
	}
	l.DoneToday = l.Day.Finished()
	switch e := l.Day.Data().Entries[i]; {
	case to == Easy && e.Why == Again:
		// A review that is too easy is a review passed.
		err = s.record(ctx, actor, Action{Exercise: e.Target, Kind: ReviewPassed, For: e.For})
	case to == Easy:
		err = s.record(ctx, actor, Action{Exercise: e.Target, Kind: TooEasy})
	}
	return l, err
}

// More adds one entry to a day's list.
func (s *Service) More(ctx context.Context, actor kernel.Actor, day string, version int64) (Listed, error) {
	l, err := s.Today(ctx, actor, day)
	if err != nil {
		return Listed{}, err
	}
	c, _, err := s.choice(ctx, actor)
	if err != nil {
		return Listed{}, err
	}
	next, ok := Next(Candidates(c), l.Day.Data().Entries)
	if !ok {
		return Listed{}, kernel.Fail(kernel.Precondition, "there is nothing more for today; everything that fits is done")
	}
	if err := l.Day.Add(next, version); err != nil {
		return Listed{}, err
	}
	l.Day, err = s.Store.SaveDay(ctx, actor, l.Day)
	return l, err
}

// Reviewed notes a review run of exercise, made for the review of another
// one or the same (story 5). It touches neither saved work nor what is
// solved; that is the wiring's part.
func (s *Service) Reviewed(ctx context.Context, actor kernel.Actor, exercise, reviewFor string, passed bool) error {
	if !s.Catalogue.Exists(exercise) || !s.Catalogue.Exists(reviewFor) {
		return kernel.Fail(kernel.NotFound, "there is no exercise %q to review", reviewFor)
	}
	kind := ReviewFailed
	if passed {
		kind = ReviewPassed
	}
	return s.record(ctx, actor, Action{Exercise: exercise, Kind: kind, For: reviewFor})
}

// Intervals returns the review intervals, for admins.
func (s *Service) Intervals(ctx context.Context, actor kernel.Actor) ([]int, error) {
	if !actor.Admin {
		return nil, kernel.Fail(kernel.Forbidden, "only admins see the settings of practice")
	}
	return s.Store.Intervals(ctx)
}

// SaveIntervals changes the review intervals.
func (s *Service) SaveIntervals(ctx context.Context, actor kernel.Actor, list []int) error {
	if !actor.Admin {
		return kernel.Fail(kernel.Forbidden, "only admins change the settings of practice")
	}
	if err := CheckIntervals(list); err != nil {
		return err
	}
	return s.Store.SaveIntervals(ctx, list)
}

// Coach is what the tutor gets on For You (story 6): the concept map, what
// matters and the latest list, as text. Nothing else about the person.
func (s *Service) Coach(ctx context.Context, actor kernel.Actor) (string, error) {
	o, err := s.Map(ctx, actor)
	if err != nil {
		return "", err
	}
	p, err := s.Store.Profile(ctx, actor)
	if err != nil {
		return "", err
	}
	days, err := s.Store.Days(ctx, actor)
	if err != nil {
		return "", err
	}
	names := map[string]string{}
	for _, k := range s.Catalogue.Concepts() {
		names[k.ID] = k.Name
	}
	var b strings.Builder
	b.WriteString("What matters, from 0 (not at all) to 4 (very):")
	for _, a := range s.Catalogue.Areas() {
		fmt.Fprintf(&b, " %s %d;", a, p.Of(a))
	}
	fmt.Fprintf(&b, " %d minutes a day; language: %s.\n\nConcept map (touched concepts only):\n", p.Minutes, p.Language)
	for _, l := range o.Levels {
		fading := ""
		if l.Fading {
			fading = ", fading"
		}
		fmt.Fprintf(&b, "- [%s](/concepts/%s): %s, certainty %s%s. %s\n", names[l.Concept], l.Concept, l.Step, l.Certainty, fading, strings.Join(l.Reasons, " "))
	}
	if len(o.Levels) == 0 {
		b.WriteString("- nothing yet\n")
	}
	b.WriteString("\nWhere to gain most:")
	for _, g := range o.Gains {
		fmt.Fprintf(&b, " %s;", names[g])
	}
	b.WriteString("\n\nToday's list:\n")
	if len(days) > 0 {
		ex := map[string]string{}
		for _, e := range s.Catalogue.Exercises() {
			ex[e.ID] = e.Name
		}
		last := days[len(days)-1]
		for _, e := range last.Entries {
			if e.State != Open && e.State != Done {
				continue
			}
			link := fmt.Sprintf("[%s](/%s)", ex[e.Target], e.Target)
			if e.Kind == ExplainerEntry {
				link = fmt.Sprintf("[explainer %s](/explained/%s)", e.Target, e.Target)
			}
			fmt.Fprintf(&b, "- %s, %s, %s: %s\n", link, e.Why, e.State, e.Reason)
		}
	}
	return b.String(), nil
}

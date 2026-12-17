package practice

import (
	"context"
	"slices"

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
	concepts := s.Catalogue.Concepts()
	levels := Map(Facts{Actions: actions, Solved: solved, Tags: s.Catalogue.Tags(), Concepts: concepts}, s.Now())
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
}

// choice gathers what a list is chosen from.
func (s *Service) choice(ctx context.Context, actor kernel.Actor) (Choice, error) {
	actions, err := s.Store.Actions(ctx, actor)
	if err != nil {
		return Choice{}, err
	}
	at, err := s.Progress.Solved(ctx, actor)
	if err != nil {
		return Choice{}, err
	}
	profile, err := s.Store.Profile(ctx, actor)
	if err != nil {
		return Choice{}, err
	}
	concepts := s.Catalogue.Concepts()
	solved := make(map[string]bool, len(at))
	for id := range at {
		solved[id] = true
	}
	return Choice{
		Profile: profile, Concepts: concepts, Exercises: s.Catalogue.Exercises(), Explainers: s.Catalogue.Explainers(), Solved: solved,
		Levels: Map(Facts{Actions: actions, Solved: at, Tags: s.Catalogue.Tags(), Concepts: concepts}, s.Now()),
	}, nil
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
		c, err := s.choice(ctx, actor)
		if err != nil {
			return Listed{}, err
		}
		d, err := s.Store.Day(ctx, actor, day)
		if err != nil {
			return Listed{}, err
		}
		if d == nil {
			d = NewDay(day, Pick(Candidates(c), c.Profile.Minutes, nil), c.Profile.Version)
		} else {
			d.Tick(c.Solved)
			if d.Stale(c.Profile.Version) {
				d.Refresh(Pick(Candidates(c), c.Profile.Minutes, d.Kept()), c.Profile.Version)
			}
		}
		if d.Changed() {
			d, err = s.Store.SaveDay(ctx, actor, d)
		}
		if !kernel.Is(err, kernel.Conflict) || try == 4 {
			return Listed{Day: d, Minutes: c.Profile.Minutes}, err
		}
	}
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
	if to == Easy {
		err = s.record(ctx, actor, Action{Exercise: l.Day.Data().Entries[i].Target, Kind: TooEasy})
	}
	return l, err
}

// More adds one entry to a day's list.
func (s *Service) More(ctx context.Context, actor kernel.Actor, day string, version int64) (Listed, error) {
	l, err := s.Today(ctx, actor, day)
	if err != nil {
		return Listed{}, err
	}
	c, err := s.choice(ctx, actor)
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

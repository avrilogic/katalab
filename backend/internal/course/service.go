package course

import (
	"context"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Service holds the use cases of learning.
type Service struct {
	Store     Store
	Catalogue Catalogue
	Now       kernel.Clock
	// Announcer may be nil; then the other pages learn of a change when they
	// load again.
	Announcer Announcer
}

// saved has the store keep w and tells the other pages.
func (s *Service) saved(ctx context.Context, actor kernel.Actor, w *Work) (*Work, error) {
	w, err := s.Store.Save(ctx, actor, w)
	if err == nil && s.Announcer != nil && !actor.Guest {
		s.Announcer.Changed(actor, w)
	}
	return w, err
}

// Overview is every course with the actor's progress.
type Overview struct {
	Courses []Course
	States  map[string]State
	// Continue is, for each course, the exercise to go on with; none for a
	// course that is solved completely.
	Continue map[string]string
	// Latest is the course the actor worked on last; empty for a new one.
	Latest string
	Areas  []Area
	// Concepts are those the exercises name.
	Concepts   []Concept
	Explainers []Explainer
}

// Overview returns all courses with the progress of the actor.
func (s *Service) Overview(ctx context.Context, actor kernel.Actor) (Overview, error) {
	works, err := s.Store.List(ctx, actor)
	if err != nil {
		return Overview{}, err
	}
	o := Overview{Courses: s.Catalogue.Courses(), States: map[string]State{}, Continue: map[string]string{}}
	o.Areas, o.Concepts = s.Catalogue.Concepts()
	o.Explainers = s.Catalogue.Explainers()
	var latest time.Time
	for _, c := range o.Courses {
		list := exercises(c)
		last, at := -1, time.Time{}
		for i, e := range list {
			w := works[e.ID]
			o.States[e.ID] = w.StateFor(e.Source)
			if !w.ChangedAt.IsZero() && !w.ChangedAt.Before(at) {
				last, at = i, w.ChangedAt
			}
		}
		if last >= 0 && !at.Before(latest) {
			o.Latest, latest = c.ID, at
		}
		if next := proceed(list, o.States, last); next != "" {
			o.Continue[c.ID] = next
		}
	}
	return o, nil
}

func exercises(c Course) []Exercise {
	var list []Exercise
	for _, l := range c.Lessons {
		list = append(list, l.Exercises...)
	}
	return list
}

// proceed returns the exercise worked on last, or if that is solved the next
// unsolved one after it, or the first unsolved one.
func proceed(list []Exercise, states map[string]State, last int) string {
	for i := range list {
		e := list[(max(last, 0)+i)%len(list)]
		if states[e.ID] != Solved {
			return e.ID
		}
	}
	return ""
}

// Open returns an exercise and what the actor has for it.
func (s *Service) Open(ctx context.Context, actor kernel.Actor, id string) (Exercise, *Work, error) {
	e, ok := s.Catalogue.Exercise(id)
	if !ok {
		return Exercise{}, nil, kernel.Fail(kernel.NotFound, "there is no exercise %q", id)
	}
	w, err := s.Store.Get(ctx, actor, e)
	return e, w, err
}

// Save keeps a source text. version is the one it is based on.
func (s *Service) Save(ctx context.Context, actor kernel.Actor, id, source string, version int64) (*Work, error) {
	if actor.Guest {
		return nil, kernel.Fail(kernel.Precondition, "the code of guests stays in their browser")
	}
	_, w, err := s.Open(ctx, actor, id)
	if err != nil {
		return nil, err
	}
	if w.Data().Version == version && w.Data().Source == source {
		return w, nil
	}
	if err := w.Write(source, version, s.Now()); err != nil {
		return nil, err
	}
	return s.saved(ctx, actor, w)
}

// Solved notes that the actor's code has passed its run.
func (s *Service) Solved(ctx context.Context, actor kernel.Actor, id string) error {
	// The page may save at the same moment; then the work is read again.
	for try := 0; ; try++ {
		_, w, err := s.Open(ctx, actor, id)
		if err != nil {
			return err
		}
		if !w.Solve(s.Now()) {
			return nil
		}
		if _, err = s.saved(ctx, actor, w); !kernel.Is(err, kernel.Conflict) || try == 4 {
			return err
		}
	}
}

// Adopt moves what a guest has solved into the actor's account and returns
// how much it was.
func (s *Service) Adopt(ctx context.Context, actor, guest kernel.Actor) (int, error) {
	if !guest.Guest || guest.ID == uuid.Nil() {
		return 0, nil
	}
	works, err := s.Store.List(ctx, guest)
	if err != nil {
		return 0, err
	}
	for id := range works {
		// An exercise that no longer exists is no loss.
		if err := s.Solved(ctx, actor, id); err != nil && !kernel.Is(err, kernel.NotFound) {
			return 0, err
		}
	}
	return len(works), s.Store.ForgetGuest(ctx, guest)
}

// Solution returns the model solution.
func (s *Service) Solution(ctx context.Context, actor kernel.Actor, id string) (string, error) {
	e, w, err := s.Open(ctx, actor, id)
	if err != nil {
		return "", err
	}
	return w.Solution(e)
}

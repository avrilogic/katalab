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
	concepts := s.Catalogue.Concepts()
	levels := Map(Facts{Actions: actions, Solved: solved, Tags: s.Catalogue.Tags(), Concepts: concepts}, s.Now())
	return Overview{Levels: levels, Gains: Gains(levels, concepts, nil)}, nil
}

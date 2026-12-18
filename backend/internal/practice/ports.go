package practice

import (
	"context"
	"time"

	"katalab/internal/kernel"
)

// Store keeps the actions of members. Every method is one transaction and
// sees only the actor's own.
type Store interface {
	Record(ctx context.Context, actor kernel.Actor, a Action) error
	// Actions returns every action of the actor in the order of time.
	Actions(ctx context.Context, actor kernel.Actor) ([]Action, error)
	// Profile returns the actor's profile, Fresh() if there is none.
	Profile(ctx context.Context, actor kernel.Actor) (Profile, error)
	// SaveProfile writes p if the stored version is still p.Version, and
	// returns the new version; otherwise kernel.Conflict.
	SaveProfile(ctx context.Context, actor kernel.Actor, p Profile) (int64, error)
	// Day returns the list of a day, or nil if there is none yet.
	Day(ctx context.Context, actor kernel.Actor, day string) (*Day, error)
	// SaveDay writes d if the stored version is still the one d was read
	// with, and returns it with its new version; otherwise kernel.Conflict.
	SaveDay(ctx context.Context, actor kernel.Actor, d *Day) (*Day, error)
	// Days returns every list of the actor, oldest first, with day and
	// entries only.
	Days(ctx context.Context, actor kernel.Actor) ([]DayData, error)
	// Intervals returns the review intervals in days.
	Intervals(ctx context.Context) ([]int, error)
	SaveIntervals(ctx context.Context, list []int) error
}

// Catalogue knows the concepts and which exercises train them.
type Catalogue interface {
	// Concepts in their order.
	Concepts() []Concept
	// Tags of every exercise that has some.
	Tags() map[string][]Tag
	// Exists tells whether there is such an exercise, tagged or not.
	Exists(exercise string) bool
	// CountsFor returns the exercise that work on this one counts for on the
	// map: a problem in one language counts for the problem, everything else
	// for itself.
	CountsFor(exercise string) string
	// Areas returns the ids of the areas that have concepts.
	Areas() []string
	// Exercises returns every exercise in the order of its course.
	Exercises() []Exercise
	Explainers() []Explainer
}

// Progress knows what the actor has solved.
type Progress interface {
	// Solved returns when each solved exercise was solved first.
	Solved(ctx context.Context, actor kernel.Actor) (map[string]time.Time, error)
}

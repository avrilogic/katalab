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
}

// Catalogue knows the concepts and which exercises train them.
type Catalogue interface {
	// Concepts in their order.
	Concepts() []Concept
	// Tags of every exercise that has some.
	Tags() map[string][]Tag
	// Exists tells whether there is such an exercise, tagged or not.
	Exists(exercise string) bool
}

// Progress knows what the actor has solved.
type Progress interface {
	// Solved returns when each solved exercise was solved first.
	Solved(ctx context.Context, actor kernel.Actor) (map[string]time.Time, error)
}

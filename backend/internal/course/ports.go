package course

import (
	"context"

	"katalab/internal/kernel"
)

// Store keeps works. Every method is one transaction and sees only the
// actor's own. Of a guest only what is solved is kept, never the source.
type Store interface {
	// Get returns an untouched work if there is none.
	Get(ctx context.Context, actor kernel.Actor, e Exercise) (*Work, error)
	// List returns every work of the actor, by exercise id. Works of
	// exercises that no longer exist are in it too.
	List(ctx context.Context, actor kernel.Actor) (map[string]Data, error)
	// Save writes w if the stored version is still the one w was read with,
	// and returns it with its new version; otherwise kernel.Conflict.
	Save(ctx context.Context, actor kernel.Actor, w *Work) (*Work, error)
	// ForgetGuest removes what a guest has solved.
	ForgetGuest(ctx context.Context, guest kernel.Actor) error
}

// Catalogue knows the courses.
type Catalogue interface {
	Courses() []Course
	// Concepts returns the areas and concepts in their order.
	Concepts() ([]Area, []Concept)
	// Explainers returns the explainers with their concepts.
	Explainers() []Explainer
	Exercise(id string) (Exercise, bool)
}

// Announcer tells the other pages of the account about a work that has
// changed. It must not wait for them.
type Announcer interface {
	Changed(actor kernel.Actor, w *Work)
}

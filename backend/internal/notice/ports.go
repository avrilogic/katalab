package notice

import (
	"context"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Store keeps notices. Every method is one transaction and sees only the
// actor's own notices; anything else is kernel.NotFound.
type Store interface {
	Insert(ctx context.Context, n *Notice) error
	Get(ctx context.Context, actor kernel.Actor, id uuid.UUID) (*Notice, error)
	// Save writes n if the stored version is still the one n was read with,
	// and returns it with its new version; otherwise kernel.Conflict.
	Save(ctx context.Context, actor kernel.Actor, n *Notice) (*Notice, error)
	// Delete removes n under the same condition.
	Delete(ctx context.Context, actor kernel.Actor, n *Notice) error
	// List is a read model: flat rows for the list, no aggregate.
	List(ctx context.Context, actor kernel.Actor, f Filter) ([]Summary, error)
}

// Filter selects a page of the list, newest first.
type Filter struct {
	// State is empty for every state.
	State State
	// Before is the id the page starts after; zero for the first page.
	Before uuid.UUID
	Limit  int
}

// Summary is one row of the list.
type Summary struct {
	ID        uuid.UUID
	State     State
	Title     string
	UpdatedAt time.Time
}

// Sender delivers a message to a webhook. Its error text is shown to the
// owner, so it names no secrets.
type Sender interface {
	Send(ctx context.Context, m Message) error
}

// Message is what leaves the service. The id stays the same when a notice is
// sent again, so the receiver can recognise a repetition.
type Message struct {
	ID    uuid.UUID
	URL   string
	Title string
	Text  string
}

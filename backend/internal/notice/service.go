package notice

import (
	"context"
	"uuid"

	"katalab/internal/kernel"
)

const (
	defaultPage = 25
	maxPage     = 100
)

// Service holds the use cases. It loads, lets the notice decide, and saves;
// it contains no rule of its own and knows nothing about SQL or protobuf.
type Service struct {
	Store  Store
	Sender Sender
	Hosts  Hosts
	Now    kernel.Clock
	NewID  kernel.IDs
}

// Create writes a draft.
func (s *Service) Create(ctx context.Context, actor kernel.Actor, c Content) (*Notice, error) {
	n, err := New(s.NewID(), actor.ID, c, s.Hosts, s.Now())
	if err != nil {
		return nil, err
	}
	return n, s.Store.Insert(ctx, n)
}

// Get returns one notice of the actor.
func (s *Service) Get(ctx context.Context, actor kernel.Actor, id uuid.UUID) (*Notice, error) {
	return s.Store.Get(ctx, actor, id)
}

// List returns a page of summaries and the id the next page starts after,
// zero on the last page. A query that decides nothing skips the aggregate,
// but never the port and its scoping.
func (s *Service) List(ctx context.Context, actor kernel.Actor, f Filter) ([]Summary, uuid.UUID, error) {
	if f.Limit < 0 || f.Limit > maxPage {
		return nil, uuid.Nil(), kernel.Fail(kernel.Invalid, "page size must be 1 to %d", maxPage)
	}
	if f.Limit == 0 {
		f.Limit = defaultPage
	}
	size := f.Limit
	f.Limit++ // one more row tells whether there is a next page
	rows, err := s.Store.List(ctx, actor, f)
	if err != nil || len(rows) <= size {
		return rows, uuid.Nil(), err
	}
	return rows[:size], rows[size-1].ID, nil
}

// Edit replaces the content of a draft.
func (s *Service) Edit(ctx context.Context, actor kernel.Actor, id uuid.UUID, version int64, c Content) (*Notice, error) {
	return s.change(ctx, actor, id, version, func(n *Notice) error { return n.Edit(c, s.Hosts, s.Now()) })
}

// Approve freezes a draft.
func (s *Service) Approve(ctx context.Context, actor kernel.Actor, id uuid.UUID, version int64) (*Notice, error) {
	return s.change(ctx, actor, id, version, func(n *Notice) error { return n.Approve(s.Now()) })
}

// Send delivers a notice in three steps: claim it, post it, note the result.
// No transaction is open while the network is used; the saved claim keeps a
// second caller away instead.
func (s *Service) Send(ctx context.Context, actor kernel.Actor, id uuid.UUID, version int64) (*Notice, error) {
	n, err := s.change(ctx, actor, id, version, func(n *Notice) error { return n.StartSending(s.Hosts, s.Now()) })
	if err != nil {
		return nil, err
	}
	// From here on the result must be noted even if the caller goes away.
	ctx = context.WithoutCancel(ctx)
	d := n.Data()
	if sent := s.Sender.Send(ctx, Message{ID: d.ID, URL: d.WebhookURL, Title: d.Title, Text: d.Text}); sent != nil {
		err = n.MarkFailed(sent.Error(), s.Now())
	} else {
		err = n.MarkDelivered(s.Now())
	}
	if err != nil {
		return nil, err
	}
	return s.Store.Save(ctx, actor, n)
}

// Delete removes a notice that is not on its way.
func (s *Service) Delete(ctx context.Context, actor kernel.Actor, id uuid.UUID, version int64) error {
	n, err := s.load(ctx, actor, id, version)
	if err != nil {
		return err
	}
	if err := n.CheckDelete(s.Now()); err != nil {
		return err
	}
	return s.Store.Delete(ctx, actor, n)
}

// Stalled tells the edge whether to warn about an unfinished delivery.
func (s *Service) Stalled(n *Notice) bool { return n.Stalled(s.Now()) }

// load returns the notice if it is still the version the caller read.
func (s *Service) load(ctx context.Context, actor kernel.Actor, id uuid.UUID, version int64) (*Notice, error) {
	n, err := s.Store.Get(ctx, actor, id)
	if err != nil {
		return nil, err
	}
	if n.d.Version != version {
		return nil, kernel.Fail(kernel.Conflict, "the notice was changed in the meantime; reload it")
	}
	return n, nil
}

// change is the shape of every use case that changes a notice.
func (s *Service) change(ctx context.Context, actor kernel.Actor, id uuid.UUID, version int64, decide func(*Notice) error) (*Notice, error) {
	n, err := s.load(ctx, actor, id, version)
	if err != nil {
		return nil, err
	}
	if err := decide(n); err != nil {
		return nil, err
	}
	return s.Store.Save(ctx, actor, n)
}

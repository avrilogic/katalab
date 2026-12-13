// Package pg stores notices in PostgreSQL. The SQL is in query.sql, sqlc
// writes the code that runs it (query.sql.go); this file translates between
// that and the core.
package pg

import (
	"context"
	"errors"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/kernel"
	"katalab/internal/notice"
)

// Store implements notice.Store.
type Store struct{ q *Queries }

var _ notice.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{q: New(db)} }

func restore(r Notice) *notice.Notice {
	return notice.Restore(notice.Data{
		ID: r.ID, OwnerID: r.OwnerID, Version: r.Version, State: r.State,
		Title: r.Title, Text: r.Text, WebhookURL: r.WebhookURL,
		Attempts: int(r.Attempts), LastError: r.LastError,
		CreatedAt: r.CreatedAt, UpdatedAt: r.UpdatedAt,
		SendingSince: orZero(r.SendingSince), DeliveredAt: orZero(r.DeliveredAt),
	})
}

// orNull stores a zero time as NULL, orZero reads it back.
func orNull(t time.Time) *time.Time {
	if t.IsZero() {
		return nil
	}
	return &t
}

func orZero(t *time.Time) time.Time {
	if t == nil {
		return time.Time{}
	}
	return *t
}

func changed() error {
	return kernel.Fail(kernel.Conflict, "the notice was changed in the meantime; reload it")
}

// Insert adds a new notice.
func (s Store) Insert(ctx context.Context, n *notice.Notice) error {
	d := n.Data()
	return s.q.InsertNotice(ctx, InsertNoticeParams{
		ID: d.ID, OwnerID: d.OwnerID, Version: d.Version, State: d.State,
		Title: d.Title, Text: d.Text, WebhookURL: d.WebhookURL,
		Attempts: int32(d.Attempts), LastError: d.LastError,
		CreatedAt: d.CreatedAt, UpdatedAt: d.UpdatedAt,
		SendingSince: orNull(d.SendingSince), DeliveredAt: orNull(d.DeliveredAt),
	})
}

// Get reads one notice of the actor.
func (s Store) Get(ctx context.Context, actor kernel.Actor, id uuid.UUID) (*notice.Notice, error) {
	r, err := s.q.GetNotice(ctx, GetNoticeParams{ID: id, OwnerID: actor.ID})
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, kernel.Fail(kernel.NotFound, "there is no such notice")
	}
	if err != nil {
		return nil, err
	}
	return restore(r), nil
}

// Save writes the notice if nobody changed it since it was read.
func (s Store) Save(ctx context.Context, actor kernel.Actor, n *notice.Notice) (*notice.Notice, error) {
	d := n.Data()
	r, err := s.q.SaveNotice(ctx, SaveNoticeParams{
		ID: d.ID, OwnerID: actor.ID, Version: d.Version, State: d.State,
		Title: d.Title, Text: d.Text, WebhookURL: d.WebhookURL,
		Attempts: int32(d.Attempts), LastError: d.LastError, UpdatedAt: d.UpdatedAt,
		SendingSince: orNull(d.SendingSince), DeliveredAt: orNull(d.DeliveredAt),
	})
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, changed()
	}
	if err != nil {
		return nil, err
	}
	return restore(r), nil
}

// Delete removes the notice if nobody changed it since it was read.
func (s Store) Delete(ctx context.Context, actor kernel.Actor, n *notice.Notice) error {
	d := n.Data()
	rows, err := s.q.DeleteNotice(ctx, DeleteNoticeParams{ID: d.ID, OwnerID: actor.ID, Version: d.Version})
	if err == nil && rows == 0 {
		return changed()
	}
	return err
}

// List reads a page of the actor's notices, newest first.
func (s Store) List(ctx context.Context, actor kernel.Actor, f notice.Filter) ([]notice.Summary, error) {
	p := ListNoticesParams{OwnerID: actor.ID, PageSize: int32(f.Limit)}
	if f.State != "" {
		p.State = new(string(f.State))
	}
	if f.Before != uuid.Nil() {
		p.Before = &f.Before
	}
	rows, err := s.q.ListNotices(ctx, p)
	if err != nil {
		return nil, err
	}
	list := make([]notice.Summary, len(rows))
	for i, r := range rows {
		list[i] = notice.Summary(r)
	}
	return list, nil
}

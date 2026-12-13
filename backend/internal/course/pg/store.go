// Package pg stores works in PostgreSQL. The SQL is in query.sql, sqlc writes
// the code that runs it; this file translates between that and the core.
package pg

import (
	"context"
	"errors"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/course"
	"katalab/internal/kernel"
)

// Store implements course.Store.
type Store struct{ q *Queries }

var _ course.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{New(db)} }

func data(r Work) course.Data {
	d := course.Data{ExerciseID: r.ExerciseID, Source: r.Source, Version: r.Version, ChangedAt: r.ChangedAt}
	if r.SolvedAt != nil {
		d.SolvedAt = *r.SolvedAt
	}
	return d
}

func optional(t time.Time) *time.Time {
	if t.IsZero() {
		return nil
	}
	return &t
}

// Get implements course.Store.
func (s Store) Get(ctx context.Context, actor kernel.Actor, e course.Exercise) (*course.Work, error) {
	if actor.Guest {
		works, err := s.List(ctx, actor)
		if d, ok := works[e.ID]; ok {
			d.Source = e.Source
			return course.Restore(e, d), err
		}
		return course.NewWork(e), err
	}
	r, err := s.q.GetWork(ctx, GetWorkParams{AccountID: actor.ID, ExerciseID: e.ID})
	if errors.Is(err, pgx.ErrNoRows) {
		return course.NewWork(e), nil
	}
	if err != nil {
		return nil, err
	}
	return course.Restore(e, data(r)), nil
}

// List implements course.Store.
func (s Store) List(ctx context.Context, actor kernel.Actor) (map[string]course.Data, error) {
	if actor.Guest {
		rows, err := s.q.ListGuestSolved(ctx, actor.ID)
		works := make(map[string]course.Data, len(rows))
		for _, r := range rows {
			works[r.ExerciseID] = course.Data{ExerciseID: r.ExerciseID, ChangedAt: r.SolvedAt, SolvedAt: r.SolvedAt}
		}
		return works, err
	}
	rows, err := s.q.ListWorks(ctx, actor.ID)
	works := make(map[string]course.Data, len(rows))
	for _, r := range rows {
		works[r.ExerciseID] = data(r)
	}
	return works, err
}

// Save implements course.Store.
func (s Store) Save(ctx context.Context, actor kernel.Actor, w *course.Work) (*course.Work, error) {
	d, saved := w.Data(), w.Saved()
	if actor.Guest {
		if saved.Data().Version != d.Version || d.SolvedAt.IsZero() {
			return nil, errors.New("the source of a guest is not stored")
		}
		return saved, s.q.InsertGuestSolved(ctx, InsertGuestSolvedParams{GuestID: actor.ID, ExerciseID: d.ExerciseID, SolvedAt: d.SolvedAt})
	}
	n, err := s.q.SaveWork(ctx, SaveWorkParams{
		AccountID: actor.ID, ExerciseID: d.ExerciseID, Source: d.Source, ChangedAt: d.ChangedAt, SolvedAt: optional(d.SolvedAt),
		Version: d.Version, NextVersion: saved.Data().Version,
	})
	if err != nil {
		return nil, err
	}
	if n == 0 {
		return nil, kernel.Fail(kernel.Conflict, "there is a newer version of your code")
	}
	return saved, nil
}

// ForgetGuest implements course.Store.
func (s Store) ForgetGuest(ctx context.Context, guest kernel.Actor) error {
	return s.q.DeleteGuestSolved(ctx, guest.ID)
}

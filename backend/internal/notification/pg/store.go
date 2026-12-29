// Package pg stores what people are told in PostgreSQL, and which ways they chose.
// The SQL is in query.sql, sqlc writes the code that runs it (query.sql.go).
package pg

import (
	"context"
	"encoding/json"
	"errors"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/kernel"
	"katalab/internal/notification"
)

// Store implements notification.Store.
type Store struct {
	db *pgxpool.Pool
	q  *Queries
}

var _ notification.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{db: db, q: New(db)} }

func restore(rows []Notification, err error) ([]notification.Entry, error) {
	list := make([]notification.Entry, len(rows))
	for i, r := range rows {
		list[i] = notification.Entry{
			News: notification.News{Kind: notification.Kind(r.Kind), Title: r.Title, Text: r.Text, Target: r.Target},
			ID:   r.ID, Account: r.AccountID, At: r.At, Listed: r.Listed, Read: r.ReadAt != nil, Daily: r.Daily,
		}
		if r.Event != nil {
			list[i].Event = *r.Event
		}
	}
	return list, err
}

// Entries reads a page of the actor's list, newest first.
func (s Store) Entries(ctx context.Context, actor kernel.Actor, f notification.Filter) ([]notification.Entry, error) {
	p := EntriesParams{AccountID: actor.ID, OnlyNew: f.OnlyNew, PageSize: int32(f.Limit)}
	if f.Before != uuid.Nil() {
		p.Before = &f.Before
	}
	return restore(s.q.Entries(ctx, p))
}

// CountNew counts what the actor has not read.
func (s Store) CountNew(ctx context.Context, actor kernel.Actor) (int64, error) {
	return s.q.CountNew(ctx, actor.ID)
}

// MarkRead marks some of the actor's entries.
func (s Store) MarkRead(ctx context.Context, actor kernel.Actor, ids []uuid.UUID, now time.Time) error {
	return s.q.MarkRead(ctx, MarkReadParams{AccountID: actor.ID, Ids: ids, Now: now})
}

// MarkReadUntil marks the actor's entries up to one.
func (s Store) MarkReadUntil(ctx context.Context, actor kernel.Actor, last uuid.UUID, now time.Time) error {
	return s.q.MarkReadUntil(ctx, MarkReadUntilParams{AccountID: actor.ID, Last: last, Now: now})
}

// Keep adds an entry, once for each event.
func (s Store) Keep(ctx context.Context, e notification.Entry) error {
	p := InsertEntryParams{
		ID: e.ID, AccountID: e.Account, Kind: string(e.Kind), Title: e.Title, Text: e.Text, Target: e.Target,
		At: e.At, Listed: e.Listed, Daily: e.Daily,
	}
	if e.Event != "" {
		p.Event = &e.Event
	}
	return s.q.InsertEntry(ctx, p)
}

// ForTheDay reads what the mail of the day has yet to tell.
func (s Store) ForTheDay(ctx context.Context, before time.Time) ([]notification.Entry, error) {
	return restore(s.q.ForTheDay(ctx, before))
}

// ToldTheDay notes that it has.
func (s Store) ToldTheDay(ctx context.Context, account uuid.UUID, before time.Time) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteTold(ctx, DeleteToldParams{AccountID: account, Before: before}); err != nil {
			return err
		}
		return q.MarkTold(ctx, MarkToldParams{AccountID: account, Before: before})
	})
}

// Forget drops what is older.
func (s Store) Forget(ctx context.Context, before time.Time) error {
	return s.q.ForgetEntries(ctx, before)
}

// way is the JSON in the database, by kind.
type way struct {
	Listed bool   `json:"listed"`
	Mail   string `json:"mail"`
}

// Ways reads what an account chose.
func (s Store) Ways(ctx context.Context, account uuid.UUID) (notification.Ways, error) {
	r, err := s.q.GetWays(ctx, account)
	if errors.Is(err, pgx.ErrNoRows) {
		return notification.Ways{}, nil
	}
	if err != nil {
		return notification.Ways{}, err
	}
	var stored map[string]way
	if err := json.Unmarshal(r.Own, &stored); err != nil {
		return notification.Ways{}, err
	}
	own := map[notification.Kind]notification.Way{}
	for k, w := range stored {
		own[notification.Kind(k)] = notification.Way{Listed: w.Listed, Mail: notification.Mail(w.Mail)}
	}
	return notification.RestoreWays(notification.Preset(r.Preset), own), nil
}

// SaveWays stores what the actor chose.
func (s Store) SaveWays(ctx context.Context, actor kernel.Actor, w notification.Ways) error {
	stored := map[string]way{}
	for k, own := range w.Own() {
		stored[string(k)] = way{Listed: own.Listed, Mail: string(own.Mail)}
	}
	own, err := json.Marshal(stored)
	if err != nil {
		return err
	}
	return s.q.SaveWays(ctx, SaveWaysParams{AccountID: actor.ID, Preset: string(w.Preset()), Own: own})
}

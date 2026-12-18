// Package pg remembers in PostgreSQL how far the answers have been read. The
// SQL is in query.sql; sqlc writes the code that runs it.
package pg

import (
	"context"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/report"
)

// Store implements report.Store.
type Store struct{ q *Queries }

var _ report.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{New(db)} }

// Cursor implements report.Store.
func (s Store) Cursor(ctx context.Context) (int64, error) { return s.q.GetCursor(ctx) }

// SaveCursor implements report.Store.
func (s Store) SaveCursor(ctx context.Context, cursor int64) error {
	return s.q.SaveCursor(ctx, cursor)
}

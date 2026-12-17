// Package pg stores the actions of the concept map in PostgreSQL. The SQL is
// in query.sql; sqlc writes the code that runs it.
package pg

import (
	"context"
	"errors"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/kernel"
	"katalab/internal/practice"
)

// Store implements practice.Store.
type Store struct{ q *Queries }

var _ practice.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{New(db)} }

// Record implements practice.Store.
func (s Store) Record(ctx context.Context, actor kernel.Actor, a practice.Action) error {
	if actor.Guest {
		return errors.New("guests leave no actions")
	}
	return s.q.InsertAction(ctx, InsertActionParams{
		AccountID: actor.ID, At: a.At, ExerciseID: a.Exercise, Kind: string(a.Kind), ConceptID: a.Concept,
	})
}

// Actions implements practice.Store.
func (s Store) Actions(ctx context.Context, actor kernel.Actor) ([]practice.Action, error) {
	if actor.Guest {
		return nil, nil
	}
	rows, err := s.q.ListActions(ctx, actor.ID)
	list := make([]practice.Action, len(rows))
	for i, r := range rows {
		list[i] = practice.Action{At: r.At, Exercise: r.ExerciseID, Kind: practice.Kind(r.Kind), Concept: r.ConceptID}
	}
	return list, err
}

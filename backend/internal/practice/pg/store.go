// Package pg stores the actions of the concept map in PostgreSQL. The SQL is
// in query.sql; sqlc writes the code that runs it.
package pg

import (
	"context"
	"encoding/json"
	"errors"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgtype"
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

// Profile implements practice.Store.
func (s Store) Profile(ctx context.Context, actor kernel.Actor) (practice.Profile, error) {
	r, err := s.q.GetProfile(ctx, actor.ID)
	if errors.Is(err, pgx.ErrNoRows) {
		return practice.Fresh(), nil
	}
	if err != nil {
		return practice.Profile{}, err
	}
	p := practice.Profile{Minutes: int(r.Minutes), Language: practice.Language(r.Language), Streak: r.Streak, Version: r.Version}
	return p, json.Unmarshal(r.Importance, &p.Importance)
}

// SaveProfile implements practice.Store.
func (s Store) SaveProfile(ctx context.Context, actor kernel.Actor, p practice.Profile) (int64, error) {
	importance, err := json.Marshal(p.Importance)
	if err != nil {
		return 0, err
	}
	if p.Importance == nil {
		importance = []byte("{}")
	}
	n, err := s.q.SaveProfile(ctx, SaveProfileParams{
		AccountID: actor.ID, Importance: importance, Minutes: int32(p.Minutes), Language: string(p.Language), Streak: p.Streak,
		Version: p.Version, NextVersion: p.Version + 1,
	})
	if err != nil {
		return 0, err
	}
	if n == 0 {
		return 0, kernel.Fail(kernel.Conflict, "your profile was changed in the meantime; please look at it again")
	}
	return p.Version + 1, nil
}

// entry is how an entry is kept in the database.
type entry struct {
	Kind     string   `json:"kind"`
	Target   string   `json:"target"`
	Why      string   `json:"why"`
	Reason   string   `json:"reason"`
	Concepts []string `json:"concepts"`
	Minutes  int      `json:"minutes"`
	State    string   `json:"state"`
}

func date(day string) (pgtype.Date, error) {
	t, err := time.Parse(time.DateOnly, day)
	return pgtype.Date{Time: t, Valid: true}, err
}

// Day implements practice.Store.
func (s Store) Day(ctx context.Context, actor kernel.Actor, day string) (*practice.Day, error) {
	d, err := date(day)
	if err != nil {
		return nil, err
	}
	r, err := s.q.GetDay(ctx, GetDayParams{AccountID: actor.ID, Day: d})
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	var kept []entry
	if err := json.Unmarshal(r.Entries, &kept); err != nil {
		return nil, err
	}
	data := practice.DayData{Day: day, ProfileVersion: r.ProfileVersion, Note: r.Note, Version: r.Version}
	for _, e := range kept {
		data.Entries = append(data.Entries, practice.Entry{
			Kind: practice.EntryKind(e.Kind), Target: e.Target, Why: practice.Why(e.Why), Reason: e.Reason,
			Concepts: e.Concepts, Minutes: e.Minutes, State: practice.State(e.State),
		})
	}
	return practice.RestoreDay(data), nil
}

// SaveDay implements practice.Store.
func (s Store) SaveDay(ctx context.Context, actor kernel.Actor, day *practice.Day) (*practice.Day, error) {
	data, saved := day.Data(), day.Saved()
	d, err := date(data.Day)
	if err != nil {
		return nil, err
	}
	kept := make([]entry, 0, len(data.Entries))
	for _, e := range data.Entries {
		kept = append(kept, entry{
			Kind: string(e.Kind), Target: e.Target, Why: string(e.Why), Reason: e.Reason, Concepts: e.Concepts, Minutes: e.Minutes, State: string(e.State),
		})
	}
	entries, err := json.Marshal(kept)
	if err != nil {
		return nil, err
	}
	n, err := s.q.SaveDay(ctx, SaveDayParams{
		AccountID: actor.ID, Day: d, Entries: entries, ProfileVersion: data.ProfileVersion, Note: data.Note,
		Version: data.Version, NextVersion: saved.Data().Version,
	})
	if err != nil {
		return nil, err
	}
	if n == 0 {
		return nil, kernel.Fail(kernel.Conflict, "the list has changed in the meantime; please look at it again")
	}
	return saved, nil
}

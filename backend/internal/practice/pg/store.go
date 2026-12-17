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
		AccountID: actor.ID, At: a.At, ExerciseID: a.Exercise, Kind: string(a.Kind), ConceptID: a.Concept, ForExercise: a.For,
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
		list[i] = practice.Action{At: r.At, Exercise: r.ExerciseID, Kind: practice.Kind(r.Kind), Concept: r.ConceptID, For: r.ForExercise}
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
	For      string   `json:"for,omitempty"`
}

func entriesOf(b []byte) ([]practice.Entry, error) {
	var kept []entry
	if err := json.Unmarshal(b, &kept); err != nil {
		return nil, err
	}
	var list []practice.Entry
	for _, e := range kept {
		list = append(list, practice.Entry{
			Kind: practice.EntryKind(e.Kind), Target: e.Target, Why: practice.Why(e.Why), Reason: e.Reason,
			Concepts: e.Concepts, Minutes: e.Minutes, State: practice.State(e.State), For: e.For,
		})
	}
	return list, nil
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
	data := practice.DayData{Day: day, ProfileVersion: r.ProfileVersion, Note: r.Note, Version: r.Version, MadeAt: r.MadeAt}
	if data.Entries, err = entriesOf(r.Entries); err != nil {
		return nil, err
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
			Kind: string(e.Kind), Target: e.Target, Why: string(e.Why), Reason: e.Reason, Concepts: e.Concepts, Minutes: e.Minutes, State: string(e.State), For: e.For,
		})
	}
	entries, err := json.Marshal(kept)
	if err != nil {
		return nil, err
	}
	n, err := s.q.SaveDay(ctx, SaveDayParams{
		AccountID: actor.ID, Day: d, Entries: entries, ProfileVersion: data.ProfileVersion, Note: data.Note, MadeAt: data.MadeAt,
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

// Days implements practice.Store.
func (s Store) Days(ctx context.Context, actor kernel.Actor) ([]practice.DayData, error) {
	rows, err := s.q.ListDays(ctx, actor.ID)
	if err != nil {
		return nil, err
	}
	list := make([]practice.DayData, 0, len(rows))
	for _, r := range rows {
		d := practice.DayData{Day: r.Day.Time.Format(time.DateOnly)}
		if d.Entries, err = entriesOf(r.Entries); err != nil {
			return nil, err
		}
		list = append(list, d)
	}
	return list, nil
}

// Intervals implements practice.Store.
func (s Store) Intervals(ctx context.Context) ([]int, error) {
	rows, err := s.q.GetSettings(ctx)
	list := make([]int, len(rows))
	for i, n := range rows {
		list[i] = int(n)
	}
	return list, err
}

// SaveIntervals implements practice.Store.
func (s Store) SaveIntervals(ctx context.Context, list []int) error {
	rows := make([]int32, len(list))
	for i, n := range list {
		rows[i] = int32(n)
	}
	return s.q.SaveSettings(ctx, rows)
}

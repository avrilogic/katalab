// Package pg stores the mails that wait in PostgreSQL, and whose turn it is to send
// them. The SQL is in query.sql, sqlc writes the code that runs it (query.sql.go).
package pg

import (
	"context"
	"encoding/json"
	"errors"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/mail"
)

// Store implements mail.Store.
type Store struct {
	db *pgxpool.Pool
	q  *Queries
}

var _ mail.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{db: db, q: New(db)} }

// letter is the JSON in the database.
type letter struct {
	To      string `json:"to"`
	Subject string `json:"subject"`
	Text    string `json:"text"`
	HTML    string `json:"html"`
}

// Add lets a mail wait.
func (s Store) Add(ctx context.Context, m mail.Waiting, now time.Time) error {
	text, err := json.Marshal(letter{To: m.To, Subject: m.Subject, Text: m.Text, HTML: m.HTML})
	if err != nil {
		return err
	}
	p := InsertMailParams{ID: m.ID, Letter: text, NextAt: now, ExpiresAt: m.ExpiresAt}
	if m.Event != "" {
		p.Event = &m.Event
	}
	if m.Account != uuid.Nil() {
		p.AccountID = &m.Account
	}
	return s.q.InsertMail(ctx, p)
}

// Next takes the next mail, if it is the turn of sender.
func (s Store) Next(ctx context.Context, sender uuid.UUID, now time.Time) (*mail.Waiting, error) {
	var next *mail.Waiting
	err := pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		mine, err := q.TakeTurn(ctx, TakeTurnParams{Sender: sender, Seconds: mail.Turn.Seconds()})
		if err != nil || mine == 0 {
			return err
		}
		r, err := q.TakeMail(ctx, TakeMailParams{Now: now, After: now.Add(mail.Turn)})
		if errors.Is(err, pgx.ErrNoRows) {
			return q.EndTurn(ctx)
		}
		if err != nil {
			return err
		}
		var l letter
		if err := json.Unmarshal(r.Letter, &l); err != nil {
			return err
		}
		next = &mail.Waiting{
			ID: r.ID, Tries: int(r.Tries), ExpiresAt: r.ExpiresAt,
			Mail: mail.Mail{To: l.To, Letter: mail.Letter{Subject: l.Subject, Text: l.Text, HTML: l.HTML}},
		}
		return nil
	})
	return next, err
}

// PutOff notes that a mail was tried in vain.
func (s Store) PutOff(ctx context.Context, id uuid.UUID, until time.Time) error {
	return s.q.PutOff(ctx, PutOffParams{ID: id, Until: until})
}

// Done removes a mail, or only its letter if it had an event.
func (s Store) Done(ctx context.Context, id uuid.UUID, now time.Time) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteMail(ctx, id); err != nil {
			return err
		}
		return q.EmptyMail(ctx, EmptyMailParams{ID: id, Now: now})
	})
}

// Forget drops old events.
func (s Store) Forget(ctx context.Context, before time.Time) error {
	return s.q.ForgetMails(ctx, before)
}

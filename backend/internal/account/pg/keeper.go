package pg

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/platform/box"
)

// LinkedWith returns all who are connected with somebody at an issuer.
func (s Store) LinkedWith(ctx context.Context, issuer string) ([]account.Account, error) {
	return restoreAll(s.q.LinkedWith(ctx, issuer))
}

// CountKeptHere counts the accounts that nobody else keeps.
func (s Store) CountKeptHere(ctx context.Context) (int, error) {
	n, err := s.q.CountKeptHere(ctx)
	return int(n), err
}

// Join adds an account and starts its first session.
func (s Store) Join(ctx context.Context, a account.Account, v account.Session) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.insert(ctx, a); err != nil {
			return err
		}
		return q.startSession(ctx, v)
	})
}

func (q *Queries) callAs(ctx context.Context, a account.Account) error {
	return q.CallAccount(ctx, CallAccountParams{ID: a.ID, Email: a.Email, Name: a.Name})
}

// CallAs stores what an account is called.
func (s Store) CallAs(ctx context.Context, a account.Account) error { return s.q.callAs(ctx, a) }

// lockKept locks an account that is still kept as it was.
func (q *Queries) lockKept(ctx context.Context, id uuid.UUID, by string) (account.Account, error) {
	a, err := found(q.LockAccount(ctx, id))
	if err == nil && a.KeptBy != by {
		err = kernel.Fail(kernel.Conflict, "this account has moved in the meantime")
	}
	return a, err
}

// HandOver lets who.Issuer keep an account from now on, all or nothing: an account
// with two keepers would have two passwords.
func (s Store) HandOver(ctx context.Context, id uuid.UUID, who account.Person, keep []byte) ([]string, error) {
	return s.ending(ctx, id, keep, func(q *Queries) error {
		a, err := q.lockKept(ctx, id, "")
		if err != nil {
			return err
		}
		taken := kernel.Fail(kernel.Exists, "one of the two is connected with somebody else")
		if a.Idp != (account.Subject{}) && a.Idp != who.Subject {
			return taken
		}
		err = q.SetKeeper(ctx, SetKeeperParams{ID: id, KeptBy: who.Issuer, IdpIssuer: &who.Issuer, IdpSub: &who.Sub})
		if unique(err) {
			return taken
		}
		if err != nil {
			return err
		}
		if err := q.callAs(ctx, a.CalledAs(who.Email, who.Name)); err != nil {
			return err
		}
		return q.HangSession(ctx, HangSessionParams{TokenHash: keep, Sid: who.Sid})
	})
}

// TakeBack keeps an account here again, all or nothing.
func (s Store) TakeBack(ctx context.Context, a account.Account, hash string, keep []byte) ([]string, error) {
	return s.ending(ctx, a.ID, keep, func(q *Queries) error {
		if _, err := q.lockKept(ctx, a.ID, a.KeptBy); err != nil {
			return err
		}
		err := q.SetKeeper(ctx, SetKeeperParams{ID: a.ID, PasswordHash: hash})
		if unique(err) {
			return kernel.Fail(kernel.Exists, "another account here has the address %s; change yours there first", a.Email)
		}
		if err != nil {
			return err
		}
		return q.HangSession(ctx, HangSessionParams{TokenHash: keep})
	})
}

// person is how somebody waits in idp_ways.
type person struct {
	Issuer string `json:"issuer"`
	Sub    string `json:"sub"`
	Email  string `json:"email"`
	Name   string `json:"name"`
	Sid    string `json:"sid"`
}

// KeepWay stores a way to idp and forgets expired ones.
func (s Store) KeepWay(ctx context.Context, w account.Way, now time.Time) error {
	p := InsertWayParams{
		TokenHash: w.TokenHash, Wish: string(w.Wish), SessionHash: w.SessionHash, Next: w.Next, Trip: w.Trip, ExpiresAt: w.ExpiresAt,
	}
	if w.AccountID != uuid.Nil() {
		p.AccountID = &w.AccountID
	}
	if who := w.Person; who != nil {
		var err error
		if p.Person, err = json.Marshal(person{who.Issuer, who.Sub, who.Email, who.Name, who.Sid}); err != nil {
			return err
		}
	}
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteExpiredWays(ctx, now); err != nil {
			return err
		}
		return q.InsertWay(ctx, p)
	})
}

func restoreWay(r IdpWay, err error) (account.Way, error) {
	if errors.Is(err, pgx.ErrNoRows) {
		return account.Way{}, kernel.Fail(kernel.NotFound, "there is no such way")
	}
	if err != nil {
		return account.Way{}, err
	}
	w := account.Way{
		TokenHash: r.TokenHash, Wish: account.Wish(r.Wish), SessionHash: r.SessionHash, Next: r.Next, Trip: r.Trip, ExpiresAt: r.ExpiresAt,
	}
	if r.AccountID != nil {
		w.AccountID = *r.AccountID
	}
	if r.Person != nil {
		var p person
		if err := json.Unmarshal(r.Person, &p); err != nil {
			return account.Way{}, err
		}
		w.Person = &account.Person{Subject: account.Subject{Issuer: p.Issuer, Sub: p.Sub}, Email: p.Email, Name: p.Name, Sid: p.Sid}
	}
	return w, nil
}

func (q *Queries) forgetWaysOf(ctx context.Context, who account.Subject) error {
	return q.DeleteWaysOf(ctx, DeleteWaysOfParams(who))
}

// ForgetWaysOf forgets the ways that wait for an answer of who.
func (s Store) ForgetWaysOf(ctx context.Context, who account.Subject) error {
	return s.q.forgetWaysOf(ctx, who)
}

// Separate takes the identity away from its account, and the sessions that hang on it.
func (s Store) Separate(ctx context.Context, who account.Subject) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		id, err := q.SeparateIdp(ctx, SeparateIdpParams{IdpIssuer: who.Issuer, IdpSub: who.Sub})
		if errors.Is(err, pgx.ErrNoRows) {
			return kernel.Fail(kernel.NotFound, "there is no such account")
		}
		if err != nil {
			return err
		}
		return q.DeleteHangingSessions(ctx, id)
	})
}

// Hold lets an account wait for the yes of an admin.
func (s Store) Hold(ctx context.Context, id uuid.UUID, now time.Time) error {
	return s.q.HoldAccount(ctx, HoldAccountParams{ID: id, Now: now})
}

// Departures counts who is gone and who waits, and forgets the older ones.
func (s Store) Departures(ctx context.Context, since time.Time) (account.Departures, error) {
	if err := s.q.DeleteOldGone(ctx, since); err != nil {
		return account.Departures{}, err
	}
	n, err := s.q.CountGone(ctx)
	return account.Departures{Gone: int(n.Gone), Held: int(n.Held)}, err
}

// ForgetIdp removes the connection with idp and the sessions that began there.
func (s Store) ForgetIdp(ctx context.Context) error { return s.q.ForgetIdp(ctx) }

// WayByToken finds a way by the hash of its token.
func (s Store) WayByToken(ctx context.Context, tokenHash []byte, now time.Time) (account.Way, error) {
	return restoreWay(s.q.WayByToken(ctx, WayByTokenParams{TokenHash: tokenHash, Now: now}))
}

// TakeWay does the same and removes it.
func (s Store) TakeWay(ctx context.Context, tokenHash []byte, now time.Time) (account.Way, error) {
	return restoreWay(s.q.TakeWay(ctx, TakeWayParams{TokenHash: tokenHash, Now: now}))
}

// StateStore keeps one text of idp-kit, sealed: the connection holds a private key,
// and what the kit knows of sessions, names and addresses. It is what the kit asks
// for.
type StateStore struct {
	store Store
	box   *box.Box
	name  string
}

// NewStateStore returns a store for the text with this name.
func NewStateStore(db *pgxpool.Pool, b *box.Box, name string) StateStore {
	return StateStore{NewStore(db), b, name}
}

func (s StateStore) open(value []byte, err error) ([]byte, error) {
	if errors.Is(err, pgx.ErrNoRows) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	text, err := s.box.Open(s.name, value)
	if err != nil {
		return nil, fmt.Errorf("idp_state %q: %w", s.name, err)
	}
	return []byte(text), nil
}

// Load returns nil if there is none yet.
func (s StateStore) Load(ctx context.Context) ([]byte, error) {
	return s.open(s.store.q.IdpState(ctx, s.name))
}

// Swap puts after in place of before, unless something else stands there by now. It
// compares what is inside: sealed twice, one text looks like two.
func (s StateStore) Swap(ctx context.Context, before, after []byte) (swapped bool, err error) {
	sealed := s.box.Seal(s.name, string(after))
	if before == nil {
		n, err := s.store.q.InsertIdpState(ctx, InsertIdpStateParams{Name: s.name, Value: sealed})
		return n == 1, err
	}
	err = pgx.BeginFunc(ctx, s.store.db, func(tx pgx.Tx) error {
		q := s.store.q.WithTx(tx)
		there, err := s.open(q.LockIdpState(ctx, s.name))
		if err != nil || there == nil || !bytes.Equal(there, before) {
			return err
		}
		swapped = true
		return q.UpdateIdpState(ctx, UpdateIdpStateParams{Name: s.name, Value: sealed})
	})
	return swapped && err == nil, err
}

// Package pg stores accounts and sessions in PostgreSQL. The SQL is in
// query.sql, sqlc writes the code that runs it (query.sql.go); this file
// translates between that and the core.
package pg

import (
	"context"
	"errors"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/account"
	"katalab/internal/kernel"
)

// Store implements account.Store.
type Store struct {
	db *pgxpool.Pool
	q  *Queries
}

var _ account.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{db: db, q: New(db)} }

func restore(r Account) account.Account {
	var google string
	if r.GoogleSub != nil {
		google = *r.GoogleSub
	}
	var idp account.Subject
	if r.IdpIssuer != nil && r.IdpSub != nil {
		idp = account.Subject{Issuer: *r.IdpIssuer, Sub: *r.IdpSub}
	}
	a := account.Account{
		GoogleSub: google,
		Idp:       idp,
		KeptBy:    r.KeptBy,
		ID:        r.ID, Email: r.Email, Name: r.Name, PasswordHash: r.PasswordHash, Admin: r.IsAdmin, CreatedAt: r.CreatedAt,
	}
	if r.EndsAt != nil {
		a.EndsAt = *r.EndsAt
	}
	if r.HeldAt != nil {
		a.HeldAt = *r.HeldAt
	}
	return a
}

func restoreAll(rows []Account, err error) ([]account.Account, error) {
	list := make([]account.Account, len(rows))
	for i, r := range rows {
		list[i] = restore(r)
	}
	return list, err
}

func unique(err error) bool {
	pe := (*pgconn.PgError)(nil)
	return errors.As(err, &pe) && pe.Code == "23505" // unique_violation
}

func found(r Account, err error) (account.Account, error) {
	if errors.Is(err, pgx.ErrNoRows) {
		return account.Account{}, kernel.Fail(kernel.NotFound, "there is no such account")
	}
	return restore(r), err
}

func orNull(s string) *string {
	if s == "" {
		return nil
	}
	return &s
}

func (q *Queries) insert(ctx context.Context, a account.Account) error {
	if err := q.DeleteEndedAccounts(ctx, &a.CreatedAt); err != nil {
		return err
	}
	p := InsertAccountParams{
		GoogleSub: orNull(a.GoogleSub), IdpIssuer: orNull(a.Idp.Issuer), IdpSub: orNull(a.Idp.Sub), KeptBy: a.KeptBy,
		ID: a.ID, Email: a.Email, Name: a.Name, PasswordHash: a.PasswordHash, IsAdmin: a.Admin, CreatedAt: a.CreatedAt,
	}
	if !a.EndsAt.IsZero() {
		p.EndsAt = &a.EndsAt
	}
	err := q.InsertAccount(ctx, p)
	if unique(err) {
		return kernel.Fail(kernel.Exists, "there is already an account for %s", a.Email)
	}
	return err
}

// Insert adds an account.
func (s Store) Insert(ctx context.Context, a account.Account) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error { return s.q.WithTx(tx).insert(ctx, a) })
}

// ByEmail finds the accounts with a (lower-case) e-mail address.
func (s Store) ByEmail(ctx context.Context, email string) ([]account.Account, error) {
	return restoreAll(s.q.AccountsByEmail(ctx, email))
}

// BySession finds a running session.
func (s Store) BySession(ctx context.Context, tokenHash []byte, now time.Time) (account.Visit, error) {
	r, err := s.q.VisitBySession(ctx, VisitBySessionParams{TokenHash: tokenHash, Now: now})
	a, err := found(r.Account, err)
	return account.Visit{Account: a, Sid: r.Sid, Since: r.Since}, err
}

// List returns every account by e-mail.
func (s Store) List(ctx context.Context) ([]account.Account, error) {
	return restoreAll(s.q.ListAccounts(ctx))
}

// ByID finds an account.
func (s Store) ByID(ctx context.Context, id uuid.UUID) (account.Account, error) {
	return found(s.q.AccountByID(ctx, id))
}

func (q *Queries) startSession(ctx context.Context, v account.Session) error {
	if err := q.DeleteExpiredSessions(ctx, v.CreatedAt); err != nil {
		return err
	}
	if err := q.DeleteEndedAccounts(ctx, &v.CreatedAt); err != nil {
		return err
	}
	return q.InsertSession(ctx, InsertSessionParams(v))
}

// StartSession stores a session and forgets expired ones, and accounts that have
// ended.
func (s Store) StartSession(ctx context.Context, v account.Session) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error { return s.q.WithTx(tx).startSession(ctx, v) })
}

// EndSession forgets a session.
func (s Store) EndSession(ctx context.Context, tokenHash []byte) error {
	return s.q.DeleteSession(ctx, tokenHash)
}

// ending runs f and ends the sessions of an account except keep, all or nothing. It
// returns those at idp that they hung on.
func (s Store) ending(ctx context.Context, id uuid.UUID, keep []byte, f func(*Queries) error) (ended []string, err error) {
	if keep == nil {
		keep = []byte{} // NULL is different from nothing
	}
	err = pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := f(q); err != nil {
			return err
		}
		ended, err = q.DeleteOtherSessions(ctx, DeleteOtherSessionsParams{AccountID: id, Keep: keep})
		return err
	})
	return ended, err
}

// SetPassword stores a hash and ends the other sessions.
func (s Store) SetPassword(ctx context.Context, id uuid.UUID, hash string, keep []byte) ([]string, error) {
	return s.ending(ctx, id, keep, func(q *Queries) error {
		return q.SetPasswordHash(ctx, SetPasswordHashParams{ID: id, PasswordHash: hash})
	})
}

// ByGoogle finds the account of a Google identity.
func (s Store) ByGoogle(ctx context.Context, sub string) (account.Account, error) {
	return found(s.q.AccountByGoogle(ctx, sub))
}

// LinkGoogle lets a Google identity sign in to an account.
func (s Store) LinkGoogle(ctx context.Context, id uuid.UUID, sub string) error {
	return s.q.LinkGoogle(ctx, LinkGoogleParams{ID: id, GoogleSub: sub})
}

// UnlinkGoogle forgets the Google identity of an account and ends its sessions.
func (s Store) UnlinkGoogle(ctx context.Context, id uuid.UUID) ([]string, error) {
	return s.ending(ctx, id, nil, func(q *Queries) error { return q.UnlinkGoogle(ctx, id) })
}

// ByIdp finds the account of a person at the identity provider.
func (s Store) ByIdp(ctx context.Context, who account.Subject) (account.Account, error) {
	return found(s.q.AccountByIdp(ctx, AccountByIdpParams{IdpIssuer: who.Issuer, IdpSub: who.Sub}))
}

// LinkIdp lets a person at the identity provider sign in to an account, and starts a
// session, if there is one.
func (s Store) LinkIdp(ctx context.Context, id uuid.UUID, who account.Subject, v *account.Session) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		n, err := q.LinkIdp(ctx, LinkIdpParams{ID: id, IdpIssuer: who.Issuer, IdpSub: who.Sub})
		if unique(err) || err == nil && n == 0 {
			return kernel.Fail(kernel.Exists, "one of the two is connected already")
		}
		if err != nil || v == nil {
			return err
		}
		return q.startSession(ctx, *v)
	})
}

// UnlinkIdp forgets the identity of an account and ends its other sessions.
func (s Store) UnlinkIdp(ctx context.Context, id uuid.UUID, keep []byte) ([]string, error) {
	return s.ending(ctx, id, keep, func(q *Queries) error {
		if err := q.UnlinkIdp(ctx, id); err != nil {
			return err
		}
		return q.HangSession(ctx, HangSessionParams{TokenHash: keep})
	})
}

// OtherAdmins is the number of other admins whose account goes on.
func (s Store) OtherAdmins(ctx context.Context, id uuid.UUID) (int, error) {
	n, err := s.q.CountOtherAdmins(ctx, id)
	return int(n), err
}

// Delete removes an account with everything that belongs to it.
func (s Store) Delete(ctx context.Context, a account.Account, gone time.Time) (ended []string, err error) {
	err = pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteLinksTo(ctx, a.Email); err != nil {
			return err
		}
		if err := q.forgetWaysOf(ctx, a.Idp); err != nil {
			return err
		}
		if ended, err = q.DeleteOtherSessions(ctx, DeleteOtherSessionsParams{AccountID: a.ID, Keep: []byte{}}); err != nil {
			return err
		}
		// Works, mails and all the others go along.
		n, err := q.DeleteAccount(ctx, a.ID)
		if err != nil || n == 0 || gone.IsZero() {
			return err
		}
		return q.NoteGone(ctx, gone)
	})
	return ended, err
}

// PutLink stores what a link stands for and forgets expired ones.
func (s Store) PutLink(ctx context.Context, l account.Link, now time.Time) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteExpiredLinks(ctx, now); err != nil {
			return err
		}
		p := InsertLinkParams{
			TokenHash: l.TokenHash, Purpose: string(l.Purpose), Email: l.Email, Name: l.Name, PasswordHash: l.PasswordHash,
			GoogleSub: l.GoogleSub, IdpIssuer: l.Idp.Issuer, IdpSub: l.Idp.Sub, ExpiresAt: l.ExpiresAt,
		}
		if l.Account != uuid.Nil() {
			p.AccountID = &l.Account
		}
		return q.InsertLink(ctx, p)
	})
}

// TakeLink returns a link and removes it, so it works once.
func (s Store) TakeLink(ctx context.Context, tokenHash []byte, purpose account.Purpose, now time.Time) (account.Link, error) {
	r, err := s.q.TakeLink(ctx, TakeLinkParams{TokenHash: tokenHash, Purpose: string(purpose), Now: now})
	if errors.Is(err, pgx.ErrNoRows) {
		return account.Link{}, kernel.Fail(kernel.NotFound, "there is no such link")
	}
	l := account.Link{
		TokenHash: r.TokenHash, Purpose: account.Purpose(r.Purpose), Email: r.Email, Name: r.Name, PasswordHash: r.PasswordHash,
		GoogleSub: r.GoogleSub, Idp: account.Subject{Issuer: r.IdpIssuer, Sub: r.IdpSub}, ExpiresAt: r.ExpiresAt,
	}
	if r.AccountID != nil {
		l.Account = *r.AccountID
	}
	return l, err
}

// PutGuest remembers a browser and forgets those not seen since before.
func (s Store) PutGuest(ctx context.Context, id uuid.UUID, tokenHash []byte, now, before time.Time) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteOldGuests(ctx, before); err != nil {
			return err
		}
		return q.InsertGuest(ctx, InsertGuestParams{ID: id, TokenHash: tokenHash, SeenAt: now})
	})
}

// Guest finds a browser again.
func (s Store) Guest(ctx context.Context, tokenHash []byte, now, before time.Time) (uuid.UUID, error) {
	id, err := s.q.GuestByToken(ctx, GuestByTokenParams{TokenHash: tokenHash, Now: now, Before: before})
	if errors.Is(err, pgx.ErrNoRows) {
		return uuid.Nil(), kernel.Fail(kernel.NotFound, "there is no such guest")
	}
	return id, err
}

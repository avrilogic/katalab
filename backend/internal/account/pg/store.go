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
	return account.Account{
		GoogleSub: google,
		Idp:       idp,
		ID:        r.ID, Email: r.Email, Name: r.Name, PasswordHash: r.PasswordHash, Admin: r.IsAdmin, CreatedAt: r.CreatedAt,
	}
}

func found(r Account, err error) (account.Account, error) {
	if errors.Is(err, pgx.ErrNoRows) {
		return account.Account{}, kernel.Fail(kernel.NotFound, "there is no such account")
	}
	return restore(r), err
}

// Insert adds an account.
func (s Store) Insert(ctx context.Context, a account.Account) error {
	var google *string
	if a.GoogleSub != "" {
		google = &a.GoogleSub
	}
	err := s.q.InsertAccount(ctx, InsertAccountParams{
		GoogleSub: google,
		ID:        a.ID, Email: a.Email, Name: a.Name, PasswordHash: a.PasswordHash, IsAdmin: a.Admin, CreatedAt: a.CreatedAt,
	})
	if pe := (*pgconn.PgError)(nil); errors.As(err, &pe) && pe.Code == "23505" { // unique_violation
		return kernel.Fail(kernel.Exists, "there is already an account for %s", a.Email)
	}
	return err
}

// ByEmail finds an account by its (lower-case) e-mail address.
func (s Store) ByEmail(ctx context.Context, email string) (account.Account, error) {
	return found(s.q.AccountByEmail(ctx, email))
}

// BySession finds the account of a running session.
func (s Store) BySession(ctx context.Context, tokenHash []byte, now time.Time) (account.Account, error) {
	return found(s.q.AccountBySession(ctx, AccountBySessionParams{TokenHash: tokenHash, Now: now}))
}

// List returns every account by e-mail.
func (s Store) List(ctx context.Context) ([]account.Account, error) {
	rows, err := s.q.ListAccounts(ctx)
	list := make([]account.Account, len(rows))
	for i, r := range rows {
		list[i] = restore(r)
	}
	return list, err
}

// StartSession stores a session and forgets expired ones.
func (s Store) StartSession(ctx context.Context, v account.Session) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteExpiredSessions(ctx, v.CreatedAt); err != nil {
			return err
		}
		return q.InsertSession(ctx, InsertSessionParams(v))
	})
}

// EndSession forgets a session.
func (s Store) EndSession(ctx context.Context, tokenHash []byte) error {
	return s.q.DeleteSession(ctx, tokenHash)
}

// SetPassword stores a hash and ends the other sessions.
func (s Store) SetPassword(ctx context.Context, id uuid.UUID, hash string, keep []byte) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.SetPasswordHash(ctx, SetPasswordHashParams{ID: id, PasswordHash: hash}); err != nil {
			return err
		}
		return q.DeleteOtherSessions(ctx, DeleteOtherSessionsParams{AccountID: id, Keep: keep})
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
func (s Store) UnlinkGoogle(ctx context.Context, id uuid.UUID) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.UnlinkGoogle(ctx, id); err != nil {
			return err
		}
		return q.DeleteSessionsOf(ctx, id)
	})
}

// ByIdp finds the account of a person at the identity provider.
func (s Store) ByIdp(ctx context.Context, who account.Subject) (account.Account, error) {
	return found(s.q.AccountByIdp(ctx, AccountByIdpParams{IdpIssuer: who.Issuer, IdpSub: who.Sub}))
}

// LinkIdp lets a person at the identity provider sign in to an account.
func (s Store) LinkIdp(ctx context.Context, id uuid.UUID, who account.Subject) error {
	return s.q.LinkIdp(ctx, LinkIdpParams{ID: id, IdpIssuer: who.Issuer, IdpSub: who.Sub})
}

// UnlinkIdp forgets the identity of an account and ends its other sessions.
func (s Store) UnlinkIdp(ctx context.Context, id uuid.UUID, keep []byte) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.UnlinkIdp(ctx, id); err != nil {
			return err
		}
		return q.DeleteOtherSessions(ctx, DeleteOtherSessionsParams{AccountID: id, Keep: keep})
	})
}

// Admins is the number of admins.
func (s Store) Admins(ctx context.Context) (int, error) {
	n, err := s.q.CountAdmins(ctx)
	return int(n), err
}

// Delete removes an account with everything that belongs to it.
func (s Store) Delete(ctx context.Context, a account.Account) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteLinksOf(ctx, a.Email); err != nil {
			return err
		}
		return q.DeleteAccount(ctx, a.ID) // sessions and works go along
	})
}

// PutLink stores what a link stands for and forgets expired ones.
func (s Store) PutLink(ctx context.Context, l account.Link, now time.Time) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		if err := q.DeleteExpiredLinks(ctx, now); err != nil {
			return err
		}
		return q.InsertLink(ctx, InsertLinkParams{
			TokenHash: l.TokenHash, Purpose: string(l.Purpose), Email: l.Email, Name: l.Name, PasswordHash: l.PasswordHash,
			GoogleSub: l.GoogleSub, IdpIssuer: l.Idp.Issuer, IdpSub: l.Idp.Sub, ExpiresAt: l.ExpiresAt,
		})
	})
}

// TakeLink returns a link and removes it, so it works once.
func (s Store) TakeLink(ctx context.Context, tokenHash []byte, purpose account.Purpose, now time.Time) (account.Link, error) {
	r, err := s.q.TakeLink(ctx, TakeLinkParams{TokenHash: tokenHash, Purpose: string(purpose), Now: now})
	if errors.Is(err, pgx.ErrNoRows) {
		return account.Link{}, kernel.Fail(kernel.NotFound, "there is no such link")
	}
	return account.Link{
		TokenHash: r.TokenHash, Purpose: account.Purpose(r.Purpose), Email: r.Email, Name: r.Name, PasswordHash: r.PasswordHash,
		GoogleSub: r.GoogleSub, Idp: account.Subject{Issuer: r.IdpIssuer, Sub: r.IdpSub}, ExpiresAt: r.ExpiresAt,
	}, err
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

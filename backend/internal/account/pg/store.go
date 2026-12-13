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
	return account.Account{
		ID: r.ID, Email: r.Email, Name: r.Name, PasswordHash: r.PasswordHash, Admin: r.IsAdmin, CreatedAt: r.CreatedAt,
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
	err := s.q.InsertAccount(ctx, InsertAccountParams{
		ID: a.ID, Email: a.Email, Name: a.Name, PasswordHash: a.PasswordHash, IsAdmin: a.Admin, CreatedAt: a.CreatedAt,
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

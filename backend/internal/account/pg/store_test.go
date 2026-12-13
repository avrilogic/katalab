package pg_test

import (
	"context"
	"testing"
	"time"
	"uuid"

	"katalab/internal/account"
	"katalab/internal/account/pg"
	"katalab/internal/kernel"
	"katalab/internal/platform/testdb"
)

func TestAccountsAndSessions(t *testing.T) {
	ctx, s := context.Background(), pg.NewStore(testdb.New(t))
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	a := account.Account{ID: uuid.NewV7(), Email: "a@example.test", Name: "A", PasswordHash: "h", CreatedAt: now}
	if err := s.Insert(ctx, a); err != nil {
		t.Fatal(err)
	}
	twin := a
	twin.ID = uuid.NewV7()
	if err := s.Insert(ctx, twin); !kernel.Is(err, kernel.Exists) {
		t.Errorf("same e-mail twice: %v", err)
	}
	if _, err := s.ByEmail(ctx, "b@example.test"); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("unknown e-mail: %v", err)
	}

	start := func(token string, at time.Time) {
		t.Helper()
		if err := s.StartSession(ctx, account.Session{TokenHash: []byte(token), AccountID: a.ID, CreatedAt: at, ExpiresAt: at.Add(time.Hour)}); err != nil {
			t.Fatal(err)
		}
	}
	signedIn := func(token string, at time.Time) bool {
		t.Helper()
		got, err := s.BySession(ctx, []byte(token), at)
		if err != nil && !kernel.Is(err, kernel.NotFound) {
			t.Fatal(err)
		}
		return err == nil && got.ID == a.ID
	}
	start("one", now)
	start("two", now)
	if !signedIn("one", now) || signedIn("one", now.Add(time.Hour)) || signedIn("other", now) {
		t.Error("a session counts until it expires")
	}
	if err := s.SetPassword(ctx, a.ID, "new", []byte("two")); err != nil {
		t.Fatal(err)
	}
	if signedIn("one", now) || !signedIn("two", now) {
		t.Error("a new password ends the other sessions and keeps this one")
	}
	if got, _ := s.ByEmail(ctx, a.Email); got.PasswordHash != "new" {
		t.Errorf("hash %q", got.PasswordHash)
	}
	if err := s.EndSession(ctx, []byte("two")); err != nil || signedIn("two", now) {
		t.Errorf("sign-out: %v", err)
	}
}

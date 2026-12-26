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
	if none, err := s.ByEmail(ctx, "b@example.test"); err != nil || len(none) != 0 {
		t.Errorf("unknown e-mail: %v, %v", none, err)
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
		return err == nil && got.Account.ID == a.ID
	}
	start("one", now)
	start("two", now)
	if !signedIn("one", now) || signedIn("one", now.Add(time.Hour)) || signedIn("other", now) {
		t.Error("a session counts until it expires")
	}
	if _, err := s.SetPassword(ctx, a.ID, "new", []byte("two")); err != nil {
		t.Fatal(err)
	}
	if signedIn("one", now) || !signedIn("two", now) {
		t.Error("a new password ends the other sessions and keeps this one")
	}
	if got, _ := s.ByEmail(ctx, a.Email); len(got) != 1 || got[0].PasswordHash != "new" {
		t.Errorf("%+v", got)
	}
	if err := s.EndSession(ctx, []byte("two")); err != nil || signedIn("two", now) {
		t.Errorf("sign-out: %v", err)
	}
}

func TestGoogle(t *testing.T) {
	ctx, s := context.Background(), pg.NewStore(testdb.New(t))
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	a := account.Account{ID: uuid.NewV7(), Email: "a@example.test", Name: "A", PasswordHash: "h", CreatedAt: now}
	other := account.Account{ID: uuid.NewV7(), Email: "b@example.test", Name: "B", GoogleSub: "sub-b", CreatedAt: now}
	for _, v := range []account.Account{a, other} {
		if err := s.Insert(ctx, v); err != nil {
			t.Fatal(err)
		}
		if err := s.StartSession(ctx, account.Session{TokenHash: []byte(v.Name), AccountID: v.ID, CreatedAt: now, ExpiresAt: now.Add(time.Hour)}); err != nil {
			t.Fatal(err)
		}
	}
	if err := s.LinkGoogle(ctx, a.ID, "sub-a"); err != nil {
		t.Fatal(err)
	}
	if got, err := s.ByGoogle(ctx, "sub-a"); err != nil || got.ID != a.ID {
		t.Errorf("connected: %v, %v", got.ID, err)
	}
	if _, err := s.UnlinkGoogle(ctx, a.ID); err != nil {
		t.Fatal(err)
	}
	if _, err := s.ByGoogle(ctx, "sub-a"); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("disconnected: %v", err)
	}
	if _, err := s.BySession(ctx, []byte("A"), now); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("its sessions must end: %v", err)
	}
	if got, err := s.BySession(ctx, []byte("B"), now); err != nil || got.Account.GoogleSub != "sub-b" {
		t.Errorf("somebody else's must stay: %v", err)
	}

	code := account.Link{TokenHash: []byte("code"), Purpose: account.ProvingGoogle, Email: a.Email, Name: "A", GoogleSub: "sub-a", ExpiresAt: now.Add(time.Hour)}
	if err := s.PutLink(ctx, code, now); err != nil {
		t.Fatal(err)
	}
	if _, err := s.TakeLink(ctx, code.TokenHash, account.UndoingGoogle, now); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("for another purpose: %v", err)
	}
	if _, err := s.TakeLink(ctx, code.TokenHash, code.Purpose, code.ExpiresAt); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("too late: %v", err)
	}
	if got, err := s.TakeLink(ctx, code.TokenHash, code.Purpose, now); err != nil || got.GoogleSub != "sub-a" {
		t.Errorf("in time: %+v, %v", got, err)
	}
	if _, err := s.TakeLink(ctx, code.TokenHash, code.Purpose, now); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("twice: %v", err)
	}
}

func TestIdp(t *testing.T) {
	ctx, s := context.Background(), pg.NewStore(testdb.New(t))
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	a := account.Account{ID: uuid.NewV7(), Email: "a@example.test", Name: "A", PasswordHash: "h", CreatedAt: now}
	b := account.Account{ID: uuid.NewV7(), Email: "b@example.test", Name: "B", PasswordHash: "h", CreatedAt: now}
	for _, v := range []account.Account{a, b} {
		if err := s.Insert(ctx, v); err != nil {
			t.Fatal(err)
		}
		for _, browser := range []string{"1", "2"} {
			if err := s.StartSession(ctx, account.Session{TokenHash: []byte(v.Name + browser), AccountID: v.ID, CreatedAt: now, ExpiresAt: now.Add(time.Hour)}); err != nil {
				t.Fatal(err)
			}
		}
	}
	who := account.Subject{Issuer: "https://id.test", Sub: "s"}
	if err := s.LinkIdp(ctx, a.ID, who, nil); err != nil {
		t.Fatal(err)
	}
	if got, err := s.ByIdp(ctx, who); err != nil || got.ID != a.ID || got.Idp != who {
		t.Errorf("connected: %+v, %v", got, err)
	}
	// The same name at another provider is somebody else.
	if _, err := s.ByIdp(ctx, account.Subject{Issuer: "https://other.test", Sub: "s"}); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("another issuer: %v", err)
	}
	if err := s.LinkIdp(ctx, b.ID, who, nil); !kernel.Is(err, kernel.Exists) {
		t.Errorf("one person at the provider opens one account: %v", err)
	}
	if _, err := s.UnlinkIdp(ctx, a.ID, []byte("A1")); err != nil {
		t.Fatal(err)
	}
	if _, err := s.ByIdp(ctx, who); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("disconnected: %v", err)
	}
	for token, want := range map[string]bool{"A1": true, "A2": false, "B1": true, "B2": true} {
		if _, err := s.BySession(ctx, []byte(token), now); (err == nil) != want {
			t.Errorf("session %s: %v", token, err)
		}
	}

	code := account.Link{TokenHash: []byte("code"), Purpose: account.ProvingIdp, Email: a.Email, Idp: who, ExpiresAt: now.Add(time.Hour)}
	if err := s.PutLink(ctx, code, now); err != nil {
		t.Fatal(err)
	}
	if got, err := s.TakeLink(ctx, code.TokenHash, account.ProvingIdp, now); err != nil || got.Idp != who {
		t.Errorf("%+v, %v", got, err)
	}
}

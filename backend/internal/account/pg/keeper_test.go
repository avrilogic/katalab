package pg_test

import (
	"context"
	"slices"
	"testing"
	"time"
	"uuid"

	"katalab/internal/account"
	"katalab/internal/account/pg"
	"katalab/internal/kernel"
	"katalab/internal/platform/box"
	"katalab/internal/platform/testdb"
)

var (
	now    = time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	issuer = "https://id.test"
)

func session(a account.Account, token, sid string) account.Session {
	return account.Session{TokenHash: []byte(token), AccountID: a.ID, CreatedAt: now, ExpiresAt: now.Add(time.Hour), Sid: sid}
}

func add(t *testing.T, s pg.Store, email string) account.Account {
	t.Helper()
	a := account.Account{ID: uuid.NewV7(), Email: email, Name: "A", PasswordHash: "h", CreatedAt: now}
	if err := s.Insert(context.Background(), a); err != nil {
		t.Fatal(err)
	}
	return a
}

// An account moves to idp and back, all or nothing.
func TestMovesThereAndBack(t *testing.T) {
	ctx, s := context.Background(), pg.NewStore(testdb.New(t))
	a, b := add(t, s, "a@example.test"), add(t, s, "b@example.test")
	for token, sid := range map[string]string{"this": "", "other": "sid-other"} {
		if err := s.StartSession(ctx, session(a, token, sid)); err != nil {
			t.Fatal(err)
		}
	}
	// At idp somebody can have the address of another account here.
	who := account.Person{Subject: account.Subject{Issuer: issuer, Sub: "s"}, Email: b.Email, Name: "There", Sid: "sid-new"}
	ended, err := s.HandOver(ctx, a.ID, who, []byte("this"))
	if err != nil || !slices.Equal(ended, []string{"sid-other"}) {
		t.Fatalf("%v, %v", ended, err)
	}
	v, err := s.BySession(ctx, []byte("this"), now)
	if moved := v.Account; err != nil || v.Sid != "sid-new" || moved.ID != a.ID || moved.KeptBy != issuer || moved.Idp != who.Subject ||
		moved.PasswordHash != "" || moved.Email != b.Email || moved.Name != "There" {
		t.Fatalf("%+v, %v", v, err)
	}
	if _, err := s.BySession(ctx, []byte("other"), now); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("the other session: %v", err)
	}
	if _, err := s.HandOver(ctx, a.ID, who, []byte("this")); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("twice: %v", err)
	}
	if _, err := s.HandOver(ctx, b.ID, who, nil); !kernel.Is(err, kernel.Exists) {
		t.Errorf("one person there keeps one account: %v", err)
	}
	same, err := s.ByEmail(ctx, b.Email)
	if err != nil || len(same) != 2 {
		t.Errorf("%+v, %v", same, err)
	}
	linked, err := s.LinkedWith(ctx, issuer)
	if n, _ := s.CountKeptHere(ctx); err != nil || len(linked) != 1 || linked[0].ID != a.ID || n != 1 {
		t.Errorf("%+v, %d kept here, %v", linked, n, err)
	}

	// Here one address is one account.
	if _, err := s.TakeBack(ctx, v.Account, "new", []byte("this")); !kernel.Is(err, kernel.Exists) {
		t.Fatalf("a taken address: %v", err)
	}
	called := v.Account
	called.Email = "c@example.test"
	if err := s.CallAs(ctx, called); err != nil {
		t.Fatal(err)
	}
	if err := s.StartSession(ctx, session(a, "third", "sid-third")); err != nil {
		t.Fatal(err)
	}
	if ended, err = s.TakeBack(ctx, called, "new", []byte("this")); err != nil || !slices.Equal(ended, []string{"sid-third"}) {
		t.Fatalf("%v, %v", ended, err)
	}
	v, err = s.BySession(ctx, []byte("this"), now)
	if back := v.Account; err != nil || v.Sid != "" || back.KeptBy != "" || back.Idp != (account.Subject{}) || back.PasswordHash != "new" || back.Email != "c@example.test" {
		t.Fatalf("%+v, %v", v, err)
	}
	if _, err := s.TakeBack(ctx, called, "again", nil); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("twice: %v", err)
	}
}

func TestJoinsAndEnds(t *testing.T) {
	ctx, s := context.Background(), pg.NewStore(testdb.New(t))
	here := add(t, s, "a@example.test")
	kept := account.Account{ID: uuid.NewV7(), Email: here.Email, Name: "B", KeptBy: issuer, Idp: account.Subject{Issuer: issuer, Sub: "s"}, CreatedAt: now}
	if err := s.Join(ctx, kept, session(kept, "kept", "sid")); err != nil {
		t.Fatal(err)
	}
	v, err := s.BySession(ctx, []byte("kept"), now)
	v.Account.CreatedAt = now // the same moment, in another time zone
	if err != nil || v.Account != kept || v.Sid != "sid" || !v.Since.Equal(now) {
		t.Errorf("%+v, %v", v, err)
	}
	twin := kept
	twin.ID = uuid.NewV7()
	if err := s.Join(ctx, twin, session(twin, "twin", "")); !kernel.Is(err, kernel.Exists) {
		t.Errorf("one person at idp has one account: %v", err)
	}
	if err := s.LinkIdp(ctx, kept.ID, account.Subject{Issuer: issuer, Sub: "x"}, nil); !kernel.Is(err, kernel.Exists) {
		t.Errorf("a second connection: %v", err)
	}
	linked := session(here, "linked", "sid-2")
	if err := s.LinkIdp(ctx, here.ID, account.Subject{Issuer: issuer, Sub: "y"}, &linked); err != nil {
		t.Fatal(err)
	}
	if ended, err := s.Delete(ctx, here, time.Time{}); err != nil || !slices.Equal(ended, []string{"sid-2"}) {
		t.Errorf("deleting: %v, %v", ended, err)
	}

	// An account that ends does not count as the last admin, and goes with the next
	// session of anybody.
	rescue := account.Account{ID: uuid.NewV7(), Email: "r@example.test", Name: "R", PasswordHash: "h", Admin: true, CreatedAt: now, EndsAt: now.Add(time.Minute)}
	if err := s.Insert(ctx, rescue); err != nil {
		t.Fatal(err)
	}
	if n, err := s.OtherAdmins(ctx, kept.ID); err != nil || n != 0 {
		t.Errorf("%d admins, %v", n, err)
	}
	later := session(kept, "later", "")
	later.CreatedAt, later.ExpiresAt = rescue.EndsAt, rescue.EndsAt.Add(time.Hour)
	if err := s.StartSession(ctx, later); err != nil {
		t.Fatal(err)
	}
	if left, err := s.ByEmail(ctx, rescue.Email); err != nil || len(left) != 0 {
		t.Errorf("%+v, %v", left, err)
	}
}

func TestWays(t *testing.T) {
	ctx, s := context.Background(), pg.NewStore(testdb.New(t))
	a := add(t, s, "a@example.test")
	w := account.Way{
		TokenHash: []byte("way"), Wish: account.WishMove, AccountID: a.ID, SessionHash: []byte("s"), Next: "/account",
		Trip: []byte(`{"state": "x"}`), Person: &account.Person{Subject: account.Subject{Issuer: issuer, Sub: "s"}, Email: "e", Name: "n", Sid: "sid"},
		ExpiresAt: now.Add(time.Minute),
	}
	if err := s.KeepWay(ctx, w, now); err != nil {
		t.Fatal(err)
	}
	if _, err := s.WayByToken(ctx, w.TokenHash, w.ExpiresAt); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("too late: %v", err)
	}
	got, err := s.WayByToken(ctx, w.TokenHash, now)
	if err != nil || got.Wish != w.Wish || got.AccountID != a.ID || string(got.SessionHash) != "s" || got.Next != w.Next || string(got.Trip) != string(w.Trip) || *got.Person != *w.Person {
		t.Errorf("%+v, %v", got, err)
	}
	if _, err := s.TakeWay(ctx, w.TokenHash, now); err != nil {
		t.Error(err)
	}
	if _, err := s.TakeWay(ctx, w.TokenHash, now); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("twice: %v", err)
	}
}

// What idp-kit keeps is sealed, and whoever comes second does not write over it.
func TestStateStore(t *testing.T) {
	ctx, db := context.Background(), testdb.New(t)
	sealed, err := box.New("0123456789abcdef0123456789abcdef")
	if err != nil {
		t.Fatal(err)
	}
	s := pg.NewStateStore(db, sealed, "connection")
	if none, err := s.Load(ctx); none != nil || err != nil {
		t.Fatalf("%q, %v", none, err)
	}
	for _, c := range []struct {
		before, after string
		want          bool
	}{{"", "one", true}, {"", "two", false}, {"two", "three", false}, {"one", "two", true}} {
		var before []byte
		if c.before != "" {
			before = []byte(c.before)
		}
		if ok, err := s.Swap(ctx, before, []byte(c.after)); ok != c.want || err != nil {
			t.Errorf("%+v: %v, %v", c, ok, err)
		}
	}
	if got, err := s.Load(ctx); string(got) != "two" || err != nil {
		t.Errorf("%q, %v", got, err)
	}
	var value []byte
	if err := db.QueryRow(ctx, `SELECT value FROM idp_state`).Scan(&value); err != nil || slices.Contains([]string{"one", "two"}, string(value)) {
		t.Errorf("%q, %v", value, err)
	}
	if none, err := pg.NewStateStore(db, sealed, "watch").Load(ctx); none != nil || err != nil {
		t.Errorf("the other text: %q, %v", none, err)
	}
	other, _ := box.New("another key, another key, another")
	if _, err := pg.NewStateStore(db, other, "connection").Load(ctx); err == nil {
		t.Error("another secret key must not look like no connection at all")
	}
}

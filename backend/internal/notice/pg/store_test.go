package pg_test

import (
	"context"
	"slices"
	"testing"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/kernel"
	"katalab/internal/notice"
	"katalab/internal/notice/pg"
	"katalab/internal/platform/testdb"
)

var (
	ctx   = context.Background()
	start = time.Date(2026, 1, 2, 3, 4, 5, 678000, time.UTC)
	hosts = notice.Hosts{"hooks.test"}
)

// owner adds an account, which notices refer to.
func owner(t *testing.T, db *pgxpool.Pool) kernel.Actor {
	t.Helper()
	id := uuid.NewV7()
	_, err := db.Exec(ctx, `INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at)
		VALUES ($1, $2, 'A', '', false, $3)`, id, id.String()+"@example.test", start)
	if err != nil {
		t.Fatal(err)
	}
	return kernel.Actor{ID: id}
}

func draft(t *testing.T, s pg.Store, a kernel.Actor, title string) *notice.Notice {
	t.Helper()
	n, err := notice.New(uuid.NewV7(), a.ID, notice.Content{Title: title, WebhookURL: "https://hooks.test"}, hosts, start)
	if err == nil {
		err = s.Insert(ctx, n)
	}
	if err != nil {
		t.Fatal(err)
	}
	return n
}

func TestRoundTripAndVersion(t *testing.T) {
	db := testdb.New(t)
	s, a := pg.NewStore(db), owner(t, db)
	n := draft(t, s, a, "one")
	read, err := s.Get(ctx, a, n.Data().ID)
	if err != nil || !same(read.Data(), n.Data()) {
		t.Fatalf("read back %+v, want %+v (%v)", read, n, err)
	}

	stale, _ := s.Get(ctx, a, n.Data().ID)
	if err := read.Approve(start); err != nil {
		t.Fatal(err)
	}
	if err := read.StartSending(hosts, start.Add(time.Second)); err != nil {
		t.Fatal(err)
	}
	saved, err := s.Save(ctx, a, read)
	if err != nil || saved.Data().Version != 2 || !saved.Data().SendingSince.Equal(start.Add(time.Second)) {
		t.Fatalf("saved %+v: %v", saved, err)
	}

	// Whoever still holds version 1 can neither save nor delete.
	if _, err := s.Save(ctx, a, stale); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("save of a stale notice: %v", err)
	}
	if err := s.Delete(ctx, a, stale); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("delete of a stale notice: %v", err)
	}
	if err := s.Delete(ctx, a, saved); err != nil {
		t.Error(err)
	}
	if _, err := s.Get(ctx, a, n.Data().ID); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("after delete: %v", err)
	}
}

func same(a, b notice.Data) bool {
	return a.CreatedAt.Equal(b.CreatedAt) && a.UpdatedAt.Equal(b.UpdatedAt) &&
		a.ID == b.ID && a.OwnerID == b.OwnerID && a.Version == b.Version && a.State == b.State &&
		a.Title == b.Title && a.Text == b.Text && a.WebhookURL == b.WebhookURL && a.Attempts == b.Attempts &&
		a.LastError == b.LastError && a.SendingSince.IsZero() == b.SendingSince.IsZero()
}

// One test per store and module: nobody reaches another account's rows.
func TestOwnership(t *testing.T) {
	db := testdb.New(t)
	s, a, b := pg.NewStore(db), owner(t, db), owner(t, db)
	n := draft(t, s, a, "mine")
	if _, err := s.Get(ctx, b, n.Data().ID); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("get: %v", err)
	}
	if _, err := s.Save(ctx, b, n); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("save: %v", err)
	}
	if err := s.Delete(ctx, b, n); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("delete: %v", err)
	}
	if rows, err := s.List(ctx, b, notice.Filter{Limit: 10}); err != nil || len(rows) != 0 {
		t.Errorf("list: %v %v", rows, err)
	}
}

func TestList(t *testing.T) {
	db := testdb.New(t)
	s, a := pg.NewStore(db), owner(t, db)
	for _, title := range []string{"1", "2", "3"} {
		draft(t, s, a, title)
	}
	titles := func(f notice.Filter) (list []string, last uuid.UUID) {
		rows, err := s.List(ctx, a, f)
		if err != nil {
			t.Fatal(err)
		}
		for _, r := range rows {
			list, last = append(list, r.Title), r.ID
		}
		return list, last
	}
	first, last := titles(notice.Filter{Limit: 2, State: notice.Draft})
	second, _ := titles(notice.Filter{Limit: 2, Before: last})
	none, _ := titles(notice.Filter{Limit: 2, State: notice.Failed})
	if !slices.Equal(first, []string{"3", "2"}) || !slices.Equal(second, []string{"1"}) || len(none) != 0 {
		t.Errorf("pages %v, %v, %v", first, second, none)
	}
}

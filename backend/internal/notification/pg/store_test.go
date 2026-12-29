package pg_test

import (
	"testing"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/kernel"
	"katalab/internal/notification"
	"katalab/internal/notification/pg"
	"katalab/internal/platform/testdb"
)

func person(t *testing.T, db *pgxpool.Pool, name string) kernel.Actor {
	t.Helper()
	id := uuid.NewV7()
	_, err := db.Exec(t.Context(), `INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at) VALUES ($1, $2, $3, '', false, now())`,
		id, name+"@example.test", name)
	if err != nil {
		t.Fatal(err)
	}
	return kernel.Actor{ID: id}
}

func start(t *testing.T) (*notification.Service, *pgxpool.Pool, *time.Time) {
	db, now := testdb.New(t), time.Date(2026, 1, 2, 5, 0, 0, 0, time.UTC)
	return &notification.Service{Store: pg.NewStore(db), Now: func() time.Time { return now }, NewID: uuid.NewV7}, db, &now
}

func tell(t *testing.T, s *notification.Service, to kernel.Actor, k notification.Kind, title, event string) bool {
	t.Helper()
	mail, err := s.Tell(t.Context(), to.ID, notification.News{Kind: k, Title: title, Text: "Words", Target: "/account", Event: event})
	if err != nil {
		t.Fatal(err)
	}
	return mail
}

func titles(t *testing.T, s *notification.Service, who kernel.Actor, f notification.Filter) (all []string) {
	t.Helper()
	list, _, err := s.Entries(t.Context(), who, f)
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range list {
		all = append(all, e.Title)
	}
	return all
}

func count(t *testing.T, s *notification.Service, who kernel.Actor, want int64) {
	t.Helper()
	if n, err := s.Count(t.Context(), who); err != nil || n != want {
		t.Errorf("%d new, want %d (%v)", n, want, err)
	}
}

func TestNobodySeesWhatIsForSomebodyElse(t *testing.T) {
	s, db, _ := start(t)
	ada, bob := person(t, db, "ada"), person(t, db, "bob")
	tell(t, s, ada, notification.Account, "first", "")
	tell(t, s, ada, notification.Account, "second", "")
	list, _, err := s.Entries(t.Context(), ada, notification.Filter{})
	if err != nil || len(list) != 2 || list[0].Title != "second" {
		t.Fatalf("newest first: %+v %v", list, err)
	}
	if got := titles(t, s, bob, notification.Filter{}); got != nil {
		t.Errorf("bob sees %v", got)
	}
	// Nor does he change anything about it.
	if err := s.MarkRead(t.Context(), bob, []uuid.UUID{list[0].ID}, list[0].ID); err != nil {
		t.Fatal(err)
	}
	count(t, s, ada, 2)
	count(t, s, bob, 0)
	if _, err := s.ChoosePreset(t.Context(), bob, notification.All); err != nil {
		t.Fatal(err)
	}
	if w, err := s.Ways(t.Context(), ada); err != nil || w.Preset() != notification.Quiet {
		t.Errorf("ada chose nothing: %+v %v", w, err)
	}

	// What came after the one that she has seen stays new.
	if err := s.MarkRead(t.Context(), ada, nil, list[1].ID); err != nil {
		t.Fatal(err)
	}
	count(t, s, ada, 1)
	if got := titles(t, s, ada, notification.Filter{OnlyNew: true}); len(got) != 1 || got[0] != "second" {
		t.Errorf("new: %v", got)
	}
	if got := titles(t, s, ada, notification.Filter{Before: list[0].ID}); len(got) != 1 || got[0] != "first" {
		t.Errorf("the next page: %v", got)
	}
}

func TestEverybodyHearsOnTheWaysTheyChose(t *testing.T) {
	s, db, now := start(t)
	ada := person(t, db, "ada")
	choose := func(listed bool, m notification.Mail) {
		t.Helper()
		if _, err := s.Choose(t.Context(), ada, notification.Answers, notification.Way{Listed: listed, Mail: m}); err != nil {
			t.Fatal(err)
		}
	}
	choose(true, notification.Daily)
	if !tell(t, s, ada, notification.Account, "always", "") || tell(t, s, ada, notification.Answers, "later", "") {
		t.Error("only what guards the account comes at once")
	}
	choose(false, notification.AtOnce)
	if !tell(t, s, ada, notification.Answers, "by mail only", "") {
		t.Error("a mail at once")
	}
	choose(false, notification.Daily)
	tell(t, s, ada, notification.Answers, "in the morning only", "")
	// Told by two processes, it is there once.
	choose(true, notification.Never)
	tell(t, s, ada, notification.Answers, "twice", "event 1")
	tell(t, s, ada, notification.Answers, "twice", "event 1")
	if got := titles(t, s, ada, notification.Filter{}); len(got) != 3 || got[0] != "twice" || got[1] != "later" {
		t.Errorf("the list: %v", got)
	}

	if due, err := s.Due(t.Context()); err != nil || len(due) != 0 {
		t.Errorf("before the hour: %+v %v", due, err)
	}
	*now = now.Add(2 * time.Hour)
	tell(t, s, ada, notification.Answers, "after the hour", "")
	due, err := s.Due(t.Context())
	if err != nil || len(due) != 1 || len(due[0].Entries) != 2 || due[0].Entries[0].Title != "later" || due[0].Entries[1].Title != "in the morning only" {
		t.Fatalf("the mail of the day: %+v %v", due, err)
	}
	if err := s.Told(t.Context(), due[0]); err != nil {
		t.Fatal(err)
	}
	if due, err := s.Due(t.Context()); err != nil || len(due) != 0 {
		t.Errorf("told once: %+v %v", due, err)
	}
	*now = now.Add(91 * 24 * time.Hour)
	if err := s.Tidy(t.Context()); err != nil {
		t.Fatal(err)
	}
	if got := titles(t, s, ada, notification.Filter{}); got != nil {
		t.Errorf("after 90 days: %v", got)
	}
}

func TestWhatWasReadIsNotInTheMailOfTheDay(t *testing.T) {
	s, db, now := start(t)
	ada, gone := person(t, db, "ada"), kernel.Actor{ID: uuid.NewV7()}
	if _, err := s.Choose(t.Context(), ada, notification.Answers, notification.Way{Listed: true, Mail: notification.Daily}); err != nil {
		t.Fatal(err)
	}
	tell(t, s, ada, notification.Answers, "seen", "")
	tell(t, s, gone, notification.Answers, "nobody is there any more", "")
	list, _, err := s.Entries(t.Context(), ada, notification.Filter{})
	if err != nil || len(list) != 1 {
		t.Fatal(list, err)
	}
	if err := s.MarkRead(t.Context(), ada, []uuid.UUID{list[0].ID}, uuid.Nil()); err != nil {
		t.Fatal(err)
	}
	*now = now.Add(2 * time.Hour)
	if due, err := s.Due(t.Context()); err != nil || len(due) != 1 || len(due[0].Entries) != 0 {
		t.Errorf("nothing left to tell: %+v %v", due, err)
	}
}

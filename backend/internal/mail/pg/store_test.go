package pg_test

import (
	"context"
	"errors"
	"slices"
	"sync"
	"testing"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/mail"
	"katalab/internal/mail/pg"
	"katalab/internal/platform/testdb"
)

// server takes mails, unless it is down. One that hangs waits until go on is closed.
type server struct {
	mu   sync.Mutex
	got  []string
	ids  []uuid.UUID
	down error
	// began and goOn are for a mail that is under way for a while.
	began, goOn chan struct{}
}

func (s *server) Send(_ context.Context, id uuid.UUID, m mail.Mail) error {
	s.mu.Lock()
	s.got, s.ids = append(s.got, m.Subject), append(s.ids, id)
	s.mu.Unlock()
	if s.began != nil {
		s.began <- struct{}{}
		<-s.goOn
	}
	return s.down
}

func (s *server) took(t *testing.T, want ...string) {
	t.Helper()
	s.mu.Lock()
	defer s.mu.Unlock()
	if !slices.Equal(s.got, want) {
		t.Errorf("the server got %q, want %q", s.got, want)
	}
}

// process is one of several on the same database, with a clock of its own.
func process(db *pgxpool.Pool, to *server, now *time.Time) *mail.Service {
	return &mail.Service{Store: pg.NewStore(db), Mailer: to, Now: func() time.Time { return *now }, NewID: uuid.NewV7}
}

func letter(subject string) mail.Mail {
	return mail.Mail{To: "ada@example.test", Letter: mail.Letter{Subject: subject, Text: "Words", HTML: "<p>Words</p>"}}
}

func post(t *testing.T, s *mail.Service, subject string, length time.Duration, event string) {
	t.Helper()
	if err := s.Post(t.Context(), letter(subject), length, event); err != nil {
		t.Fatal(err)
	}
}

func deliver(t *testing.T, s *mail.Service) []error {
	t.Helper()
	failed, err := s.Deliver(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	return failed
}

func TestAMailWaitsForTheServer(t *testing.T) {
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	s := &server{down: errors.New("421 come back later")}
	p := process(testdb.New(t), s, &now)
	post(t, p, "news", 3*time.Hour, "")
	post(t, p, "a code", 5*time.Minute, "")
	if failed := deliver(t, p); len(failed) != 2 {
		t.Errorf("both fail: %v", failed)
	}
	s.took(t, "a code", "news") // what runs out first goes first
	if failed := deliver(t, p); len(failed) != 0 {
		t.Errorf("not again at once: %v", failed)
	}
	now = now.Add(time.Minute)
	deliver(t, p)
	s.took(t, "a code", "news", "a code", "news")
	// The code is worth nothing any more, the news still is.
	now, s.down = now.Add(10*time.Minute), nil
	if failed := deliver(t, p); len(failed) != 1 {
		t.Errorf("given up: %v", failed)
	}
	s.took(t, "a code", "news", "a code", "news", "news")
	if s.ids[1] != s.ids[4] {
		t.Error("the same mail has the same id each time")
	}
	now = now.Add(2 * time.Hour)
	deliver(t, p)
	s.took(t, "a code", "news", "a code", "news", "news")
}

func TestTwoProcessesTellAnEventOnce(t *testing.T) {
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	db := testdb.New(t)
	s := &server{began: make(chan struct{}, 9), goOn: make(chan struct{})}
	one, two := process(db, s, &now), process(db, s, &now)
	post(t, one, "the certificate runs out", time.Hour, "certificate 7")
	post(t, two, "the certificate runs out", time.Hour, "certificate 7")
	post(t, two, "something else", time.Hour, "")

	var done sync.WaitGroup
	done.Go(func() { deliver(t, one) })
	<-s.began
	// While one sends, two does not, not even the other mail.
	deliver(t, two)
	s.took(t, "the certificate runs out")
	close(s.goOn)
	done.Wait()
	s.took(t, "the certificate runs out", "something else")

	// It stays told, until nobody can notice it any more.
	post(t, two, "the certificate runs out", time.Hour, "certificate 7")
	deliver(t, two)
	s.took(t, "the certificate runs out", "something else")
	now = now.Add(31 * 24 * time.Hour)
	if err := one.Tidy(t.Context()); err != nil {
		t.Fatal(err)
	}
	post(t, two, "the certificate runs out", time.Hour, "certificate 7")
	deliver(t, two)
	s.took(t, "the certificate runs out", "something else", "the certificate runs out")
}

func TestAnotherOneGoesOnWhenTheSenderIsGone(t *testing.T) {
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	db := testdb.New(t)
	s := &server{}
	gone, other := process(db, s, &now), process(db, s, &now)
	post(t, gone, "news", 3*time.Hour, "")
	// It takes the mail, and is never heard of again.
	if m, err := gone.Store.Next(t.Context(), uuid.NewV7(), now); err != nil || m == nil {
		t.Fatal(m, err)
	}
	now = now.Add(2 * mail.Turn)
	deliver(t, other)
	s.took(t) // it is still the turn of the first, by the clock of the database
	if _, err := db.Exec(t.Context(), `UPDATE mail_turn SET until = clock_timestamp() - interval '1 second'`); err != nil {
		t.Fatal(err)
	}
	deliver(t, other)
	s.took(t, "news")
}

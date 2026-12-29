package mail

import (
	"context"
	"errors"
	"testing"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

type fake struct {
	sent []Mail
	err  error
}

func (f *fake) Send(_ context.Context, _ uuid.UUID, m Mail) error {
	f.sent = append(f.sent, m)
	return f.err
}

func TestSendTest(t *testing.T) {
	ctx := context.Background()
	admin, person := kernel.Actor{Admin: true}, kernel.Actor{}
	off := &Service{}
	if _, err := off.SendTest(ctx, admin, "a@b.test"); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("without a server: %v", err)
	}
	f := &fake{}
	s := &Service{Mailer: f, NewID: uuid.NewV7}
	if _, err := s.SendTest(ctx, person, "a@b.test"); !kernel.Is(err, kernel.Forbidden) {
		t.Errorf("without the right: %v", err)
	}
	if _, err := s.SendTest(ctx, admin, " "); !kernel.Is(err, kernel.Invalid) {
		t.Errorf("no address: %v", err)
	}
	if to, err := s.SendTest(ctx, admin, " a@b.test "); err != nil || to != "a@b.test" || len(f.sent) != 1 {
		t.Errorf("sent: %q %v %+v", to, err, f.sent)
	}
	f.err = errors.New("550 relay denied")
	if _, err := s.SendTest(ctx, admin, "a@b.test"); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("a server's refusal reaches the admin: %v", err)
	}
}

func TestPause(t *testing.T) {
	for tries, minutes := range map[int]time.Duration{0: 1, 1: 2, 3: 8, 5: 32, 6: 60, 1000: 60} {
		if got := pause(tries); got != minutes*time.Minute {
			t.Errorf("after %d tries %v, want %d minutes", tries, got, minutes)
		}
	}
}

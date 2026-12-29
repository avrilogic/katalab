package mail

import (
	"context"
	"errors"
	"fmt"
	"time"
	"uuid"
)

// Waiting is a mail until the mail server has taken it.
type Waiting struct {
	ID uuid.UUID
	Mail
	// Tries is how often it was tried in vain.
	Tries int
	// ExpiresAt is when it is worth nothing any more.
	ExpiresAt time.Time
	// Event names what it tells and whom, if several processes may notice it: the
	// same is written down once. Empty: only one can.
	Event string
}

// Store keeps the mails that wait, and whose turn it is to send them.
type Store interface {
	// Add leaves out what has an event that is there already.
	Add(ctx context.Context, m Waiting, now time.Time) error
	// Next begins or goes on with the turn of sender, unless somebody else has it,
	// and takes the mail that runs out first. It is due again after the turn, in
	// case its sender is gone then. Nil: nothing is due and the turn is over, or
	// somebody else is sending. They look again after each mail, so they also send
	// what was written down before this question.
	Next(ctx context.Context, sender uuid.UUID, now time.Time) (*Waiting, error)
	// PutOff: it was tried once more in vain.
	PutOff(ctx context.Context, id uuid.UUID, until time.Time) error
	// Done: it is sent, or too old. Only its event stays.
	Done(ctx context.Context, id uuid.UUID, now time.Time) error
	// Forget drops the events of mails that were done before.
	Forget(ctx context.Context, before time.Time) error
}

const (
	// Turn is how long one process alone sends, counted anew with each mail. If it
	// is gone, another one goes on after that.
	Turn = time.Minute
	// longestPause between two tries.
	longestPause = time.Hour
	// remembered: so long an event is not told once more.
	remembered = 30 * 24 * time.Hour
)

// Post lets a mail wait; Deliver sends it. length is how long it is worth sending.
// An event that several processes may notice, named with whom it is for, is told
// once.
func (s *Service) Post(ctx context.Context, m Mail, length time.Duration, event string) error {
	if s.Mailer == nil {
		return nil
	}
	now := s.Now()
	return s.Store.Add(ctx, Waiting{ID: s.NewID(), Mail: m, ExpiresAt: now.Add(length), Event: event}, now)
}

// Deliver sends what is due, unless somebody else does. When ctx ends it stops after
// the mail that is under way. failed says what did not go out; it is tried again
// until it runs out.
func (s *Service) Deliver(ctx context.Context) (failed []error, err error) {
	if s.Mailer == nil {
		return nil, nil
	}
	sender := s.NewID()
	// A mail that the server has taken must be noted, or it goes out twice.
	whole := context.WithoutCancel(ctx)
	for ctx.Err() == nil {
		m, err := s.Store.Next(whole, sender, s.Now())
		if err != nil || m == nil {
			return failed, err
		}
		if !m.ExpiresAt.After(s.Now()) {
			failed = append(failed, fmt.Errorf("%q: %w", m.Subject, errTooOld))
			err = s.Store.Done(whole, m.ID, s.Now())
		} else if no := s.Mailer.Send(whole, m.ID, m.Mail); no != nil {
			failed = append(failed, fmt.Errorf("%q: %w", m.Subject, no))
			err = s.Store.PutOff(whole, m.ID, s.Now().Add(pause(m.Tries)))
		} else {
			err = s.Store.Done(whole, m.ID, s.Now())
		}
		if err != nil {
			return failed, err
		}
	}
	return failed, nil
}

var errTooOld = errors.New("given up, it is too old")

// Tidy drops what is over.
func (s *Service) Tidy(ctx context.Context) error {
	return s.Store.Forget(ctx, s.Now().Add(-remembered))
}

// pause is how long to wait after so many tries before: 1, 2, 4 … minutes.
func pause(tries int) time.Duration {
	return min(time.Minute<<min(max(tries, 0), 10), longestPause)
}

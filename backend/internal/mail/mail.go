// Package mail sends mails: they wait in the database until the mail server has
// taken them, and of several processes one sends (docu/mail.md). Other modules do
// not import it: a module that has something to tell declares a small port of its
// own, and the wiring connects both. So the module can be deleted without touching
// the others.
package mail

import (
	"context"
	"errors"
	"strings"
	"uuid"

	"katalab/internal/kernel"
)

// Letter is what a mail says, twice: a mail program shows the one that it can.
type Letter struct {
	Subject, Text, HTML string
}

// Mail is a letter to one address.
type Mail struct {
	To string
	// Account is whose address that is, if somebody's: what waits for them goes with it.
	Account uuid.UUID
	Letter
}

// Mailer hands mails to a mail server.
type Mailer interface {
	// Send returns nil once the server has taken it. id stays the same when a mail
	// is sent again. It gives up well within Turn, or somebody else would send the
	// same mail meanwhile.
	Send(ctx context.Context, id uuid.UUID, m Mail) error
}

// Settings say how mail goes out.
type Settings struct {
	Configured bool
	Host, From string
}

// Service sends mails and checks the mail setup.
type Service struct {
	Store Store
	// Mailer is nil when no mail server is set. Then nothing waits either.
	Mailer   Mailer
	Settings Settings
	// Test is what the test mail says.
	Test  Letter
	Now   kernel.Clock
	NewID kernel.IDs
}

// SendNow sends a mail past those that wait, and nothing of it is written down: for one with
// a code, or with a link that opens something. Whoever asked for it waits for it, so they
// hear at once if it does not go out.
func (s *Service) SendNow(ctx context.Context, m Mail) error {
	return s.Mailer.Send(ctx, s.NewID(), m)
}

// Show returns the settings.
func (s *Service) Show(actor kernel.Actor) (Settings, error) {
	if err := actor.Manages(); err != nil {
		return Settings{}, err
	}
	return s.Settings, nil
}

// SendTest sends a test mail to to, past those that wait.
func (s *Service) SendTest(ctx context.Context, actor kernel.Actor, to string) (string, error) {
	if err := actor.Manages(); err != nil {
		return "", err
	}
	if s.Mailer == nil {
		return "", kernel.Fail(kernel.Precondition, "no mail server is set (KATALAB_SMTP_HOST)")
	}
	if to = strings.TrimSpace(to); to == "" {
		return "", kernel.Fail(kernel.Invalid, "enter the address the test mail goes to")
	}
	err := s.SendNow(ctx, Mail{To: to, Letter: s.Test})
	var refusal *kernel.Error
	if err != nil && !errors.As(err, &refusal) {
		// The admin needs the server's answer to fix the settings.
		return "", kernel.Fail(kernel.Precondition, "sending failed: %v", err)
	}
	return to, err
}

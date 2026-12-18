// Package report passes bug reports, ideas and questions on to the operator's
// inbox (postgate) and brings the answers back by mail. It keeps nothing of
// what people write.
package report

import (
	"bytes"
	"context"
	"fmt"
	"log/slog"
	"strings"
	"time"
	"unicode"
	"unicode/utf8"
	"uuid"

	"katalab/internal/kernel"
)

// Kind of a report.
type Kind string

// Kinds of a report.
const (
	Bug      Kind = "bug"
	Idea     Kind = "idea"
	Question Kind = "question"
)

// Limits. A value over its limit is refused, not cut, so that the person sees
// what is missing. The screenshot has to fit into a call of 1 MiB as base64.
const (
	MaxTitle      = 200
	MaxText       = 10_000
	MaxContact    = 200
	MaxDetail     = 500
	MaxScreenshot = 600 << 10

	perHourMember = 10
	// Guests count by network address, and all of them together, so that
	// nobody fills the inbox from many addresses.
	perHourGuest  = 3
	perHourGuests = 30
)

// Report is what a person writes, and what the page adds if they agree.
type Report struct {
	// RequestID makes a retry of the same report safe.
	RequestID   uuid.UUID
	Kind        Kind
	Title, Text string
	// Contact is how to reach a guest who wants an answer.
	Contact                           string
	Page, Exercise, LastResult, Agent string
	Screenshot                        []byte

	// Reporter is the account, nil for a guest; the service sets it.
	Reporter *uuid.UUID
}

// Update is news about a report.
type Update struct {
	Cursor int64
	Number int
	// Reporter is what Report.Reporter was, empty for a guest.
	Reporter string
	// Text is what the operator wrote; empty if only the state has changed.
	Text string
	At   time.Time
}

// Inbox is where the reports go.
type Inbox interface {
	// Submit returns the number of the report. kernel.Unavailable: try again
	// later; kernel.Invalid: the inbox refuses this report.
	Submit(ctx context.Context, r Report) (int, error)
	// Updates returns what came after the cursor, oldest first.
	Updates(ctx context.Context, after int64) ([]Update, error)
}

// Store remembers how far the updates have been read.
type Store interface {
	Cursor(ctx context.Context) (int64, error)
	SaveCursor(ctx context.Context, cursor int64) error
}

// Service takes reports and delivers answers.
type Service struct {
	// Inbox is nil if the operator has none.
	Inbox Inbox
	Store Store
	// Answer writes to a member. An account that is gone is no error.
	Answer func(ctx context.Context, account uuid.UUID, subject, text string) error
	Now    kernel.Clock

	quota quota
}

// Submit passes a report on and returns its number. client is the network
// address of the caller.
func (s *Service) Submit(ctx context.Context, actor kernel.Actor, client string, r Report) (int, error) {
	if s.Inbox == nil {
		return 0, kernel.Fail(kernel.Precondition, "this installation takes no reports")
	}
	r, err := clean(r)
	if err != nil {
		return 0, err
	}
	limits := []limit{{"member " + actor.ID.String(), perHourMember}}
	if actor.Guest {
		limits = []limit{{"guest " + client, perHourGuest}, {"guests", perHourGuests}}
	} else {
		r.Reporter, r.Contact = &actor.ID, ""
	}
	if !s.quota.take(limits, s.Now()) {
		return 0, kernel.Fail(kernel.Exhausted, "at most %d reports an hour; try again later", limits[0].max)
	}
	return s.Inbox.Submit(ctx, r)
}

// clean trims the values and checks them.
func clean(r Report) (Report, error) {
	if r.RequestID == uuid.Nil() {
		return r, kernel.Fail(kernel.Invalid, "the report needs a request id")
	}
	switch r.Kind {
	case Bug, Idea, Question:
	default:
		return r, kernel.Fail(kernel.Invalid, "choose what it is: a bug, an idea or a question")
	}
	for _, f := range []struct {
		name     string
		value    *string
		max      int
		required bool
		lines    bool
	}{
		{"title", &r.Title, MaxTitle, true, false},
		{"description", &r.Text, MaxText, true, true},
		{"contact", &r.Contact, MaxContact, false, false},
		{"page", &r.Page, MaxDetail, false, false},
		{"exercise", &r.Exercise, MaxDetail, false, false},
		{"last result", &r.LastResult, MaxDetail, false, false},
		{"browser", &r.Agent, MaxDetail, false, false},
	} {
		v := strings.TrimSpace(strings.ReplaceAll(*f.value, "\r\n", "\n"))
		if f.required && v == "" {
			return r, kernel.Fail(kernel.Invalid, "the %s is missing", f.name)
		}
		if utf8.RuneCountInString(v) > f.max {
			return r, kernel.Fail(kernel.Invalid, "the %s may have at most %d characters", f.name, f.max)
		}
		if !utf8.ValidString(v) || strings.ContainsFunc(v, func(c rune) bool {
			return unicode.IsControl(c) && !(f.lines && (c == '\n' || c == '\t'))
		}) {
			return r, kernel.Fail(kernel.Invalid, "the %s has characters that do not belong there", f.name)
		}
		*f.value = v
	}
	if len(r.Screenshot) > MaxScreenshot {
		return r, kernel.Fail(kernel.Invalid, "the screenshot may have at most %d KB", MaxScreenshot>>10)
	}
	if len(r.Screenshot) > 0 && !isImage(r.Screenshot) {
		return r, kernel.Fail(kernel.Invalid, "the screenshot must be a PNG, JPEG or WebP image")
	}
	return r, nil
}

func isImage(b []byte) bool {
	return bytes.HasPrefix(b, []byte("\x89PNG\r\n\x1a\n")) || bytes.HasPrefix(b, []byte("\xff\xd8\xff")) ||
		len(b) >= 12 && string(b[:4]) == "RIFF" && string(b[8:12]) == "WEBP"
}

// patience is how long a mail that cannot be sent is tried again.
const patience = 24 * time.Hour

// Deliver brings the answers since the last time to the members who reported.
// Guests left an address if they wanted one, which the operator sees. A mail
// that fails is tried again at the next call, for a day; until then the ones
// after it wait, so that none is lost.
func (s *Service) Deliver(ctx context.Context) error {
	cursor, err := s.Store.Cursor(ctx)
	if err != nil {
		return err
	}
	list, err := s.Inbox.Updates(ctx, cursor)
	if err != nil {
		return err
	}
	for _, u := range list {
		if id, err := uuid.Parse(u.Reporter); err == nil && u.Text != "" {
			subject, text := letter(u)
			if err := s.Answer(ctx, id, subject, text); err != nil {
				if s.Now().Sub(u.At) < patience {
					return err
				}
				slog.Error("gave up on the answer to a report", "number", u.Number, "err", err)
			}
		}
		if err := s.Store.SaveCursor(ctx, u.Cursor); err != nil {
			return err
		}
	}
	return nil
}

func letter(u Update) (subject, text string) {
	var b strings.Builder
	b.WriteString("Hello,\n\nthere is an answer to what you reported at KataLab:\n\n")
	b.WriteString(strings.TrimSpace(u.Text))
	b.WriteString("\n\nNobody reads replies to this mail. If something is still wrong, please report\nit again at KataLab and name the number in the subject.\n")
	return fmt.Sprintf("Your KataLab report #%d", u.Number), b.String()
}

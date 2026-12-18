package report

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

var noon = time.Date(2026, 12, 18, 12, 0, 0, 0, time.UTC)

// box is an inbox and a store in memory.
type box struct {
	got     []Report
	updates []Update
	cursor  int64
}

func (b *box) Submit(_ context.Context, r Report) (int, error) {
	b.got = append(b.got, r)
	return len(b.got), nil
}

func (b *box) Updates(_ context.Context, after int64) (list []Update, _ error) {
	for _, u := range b.updates {
		if u.Cursor > after {
			list = append(list, u)
		}
	}
	return list, nil
}
func (b *box) Cursor(context.Context) (int64, error) { return b.cursor, nil }
func (b *box) SaveCursor(_ context.Context, c int64) error {
	b.cursor = c
	return nil
}

func good() Report {
	return Report{RequestID: uuid.New(), Kind: Bug, Title: " It breaks ", Text: "line one\r\nline two", Contact: "me@example.test"}
}

var guest = kernel.Actor{Guest: true}

func TestSubmit(t *testing.T) {
	b := &box{}
	s := &Service{Inbox: b, Now: func() time.Time { return noon }}
	member := kernel.Actor{ID: uuid.New()}
	for _, a := range []kernel.Actor{member, guest} {
		if _, err := s.Submit(t.Context(), a, "10.0.0.1", good()); err != nil {
			t.Fatal(err)
		}
	}
	if r := b.got[0]; r.Title != "It breaks" || r.Text != "line one\nline two" || r.Contact != "" || *r.Reporter != member.ID {
		t.Errorf("of a member: %+v", r)
	}
	if r := b.got[1]; r.Contact != "me@example.test" || r.Reporter != nil {
		t.Errorf("of a guest: %+v", r)
	}
	if _, err := new(Service).Submit(t.Context(), member, "", good()); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("without an inbox: %v", err)
	}
}

func TestRules(t *testing.T) {
	png := "\x89PNG\r\n\x1a\n"
	for name, c := range map[string]struct {
		change func(*Report)
		says   string // empty: allowed
	}{
		"as it is":       {func(*Report) {}, ""},
		"no id":          {func(r *Report) { r.RequestID = uuid.Nil() }, "request id"},
		"no kind":        {func(r *Report) { r.Kind = "" }, "bug, an idea"},
		"no title":       {func(r *Report) { r.Title = " " }, "title is missing"},
		"no text":        {func(r *Report) { r.Text = "\n" }, "description is missing"},
		"long title":     {func(r *Report) { r.Title = strings.Repeat("ä", 201) }, "at most 200"},
		"longest title":  {func(r *Report) { r.Title = strings.Repeat("ä", 200) }, ""},
		"title of lines": {func(r *Report) { r.Title = "a\nb" }, "do not belong"},
		"control":        {func(r *Report) { r.Agent = "a\x00b" }, "browser has characters"},
		"not UTF-8":      {func(r *Report) { r.Page = "\xff" }, "page has characters"},
		"picture":        {func(r *Report) { r.Screenshot = []byte(png) }, ""},
		"page as image":  {func(r *Report) { r.Screenshot = []byte("<svg>") }, "must be a PNG"},
		"large picture":  {func(r *Report) { r.Screenshot = []byte(png + strings.Repeat("x", MaxScreenshot)) }, "600 KB"},
	} {
		r := good()
		c.change(&r)
		s := &Service{Inbox: &box{}, Now: func() time.Time { return noon }}
		_, err := s.Submit(t.Context(), guest, "", r)
		if c.says == "" && err != nil || c.says != "" && (!kernel.Is(err, kernel.Invalid) || !strings.Contains(err.Error(), c.says)) {
			t.Errorf("%s: %v, want %q", name, err, c.says)
		}
	}
}

func TestLimits(t *testing.T) {
	now := noon
	s := &Service{Inbox: &box{}, Now: func() time.Time { return now }}
	many := func(a kernel.Actor, client string) (n int) {
		for range 100 {
			_, err := s.Submit(t.Context(), a, client, good())
			if kernel.Is(err, kernel.Exhausted) {
				return n
			}
			if err != nil {
				t.Fatal(err)
			}
			n++
		}
		return n
	}
	if n := many(guest, "10.0.0.1"); n != 3 {
		t.Errorf("a guest: %d", n)
	}
	others := 0
	for i := range 20 {
		others += many(guest, "10.0.1."+string(rune('a'+i)))
	}
	if others != 27 {
		t.Errorf("all other guests: %d", others)
	}
	// Guests use nothing up for the members.
	if n := many(kernel.Actor{ID: uuid.New()}, "10.0.0.1"); n != 10 {
		t.Errorf("a member: %d", n)
	}
	now = now.Add(time.Hour)
	if n := many(guest, "10.0.0.1"); n != 3 {
		t.Errorf("an hour later: %d", n)
	}
}

func TestDeliver(t *testing.T) {
	member := uuid.New()
	b := &box{updates: []Update{
		{Cursor: 3, Number: 7, Reporter: member.String(), At: noon},                 // only a new state
		{Cursor: 4, Number: 8, Text: "to a guest", At: noon},                        // no account
		{Cursor: 5, Number: 7, Reporter: member.String(), Text: "Fixed.", At: noon}, // an answer
		{Cursor: 6, Number: 7, Reporter: member.String(), Text: "Really.", At: noon},
	}}
	now := noon
	var sent []string
	var broken error
	s := &Service{Inbox: b, Store: b, Now: func() time.Time { return now },
		Answer: func(_ context.Context, id uuid.UUID, subject, text string) error {
			if broken != nil {
				return broken
			}
			if id != member {
				t.Errorf("mail to %s", id)
			}
			sent = append(sent, subject+"\n"+text)
			return nil
		}}

	broken = errors.New("no mail server")
	if err := s.Deliver(t.Context()); !errors.Is(err, broken) || b.cursor != 4 {
		t.Fatalf("with a broken mail server: %v, cursor %d", err, b.cursor)
	}
	broken = nil
	for range 2 { // the second time there is nothing new
		if err := s.Deliver(t.Context()); err != nil {
			t.Fatal(err)
		}
	}
	if len(sent) != 2 || !strings.Contains(sent[0], "report #7") || !strings.Contains(sent[0], "Fixed.") || b.cursor != 6 {
		t.Errorf("cursor %d, sent %q", b.cursor, sent)
	}

	// An address that never works holds the others up for a day, no longer.
	b.cursor, broken, now = 4, errors.New("no such mailbox"), noon.Add(patience)
	if err := s.Deliver(t.Context()); err != nil || b.cursor != 6 {
		t.Errorf("a day later: %v, cursor %d", err, b.cursor)
	}
}

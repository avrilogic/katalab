package server

import (
	"context"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"
	"uuid"

	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/mail"
	mailpg "katalab/internal/mail/pg"
	"katalab/internal/notification"
	notificationpg "katalab/internal/notification/pg"
	"katalab/internal/platform/paper"
	"katalab/internal/platform/testdb"
	"katalab/internal/report"
)

type postbox struct {
	mu   sync.Mutex
	sent []mail.Mail
}

func (b *postbox) Send(_ context.Context, _ uuid.UUID, m mail.Mail) error {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.sent = append(b.sent, m)
	return nil
}

func (b *postbox) subjects() (all []string) {
	for _, m := range b.sent {
		all = append(all, m.To+": "+m.Subject)
	}
	return all
}

// Everybody hears of what is for them, once; and two processes write one mail of the day.
func TestNews(t *testing.T) {
	db, out := testdb.New(t), &postbox{}
	at := time.Date(2026, 1, 2, 5, 0, 0, 0, time.UTC)
	clock := func() time.Time { return at }
	accounts := Accounts(db)
	n := &news{
		accounts:      accounts,
		notifications: &notification.Service{Store: notificationpg.NewStore(db), Now: clock, NewID: uuid.NewV7},
		mails:         &mail.Service{Store: mailpg.NewStore(db), Mailer: out, Now: clock, NewID: uuid.NewV7},
		house:         paper.House{Name: "KataLab", Origin: "https://katalab.example.org"},
		wake:          make(chan struct{}, 1),
	}
	accounts.News = n
	create := func(email string, admin bool) account.Account {
		a, _, err := accounts.Create(t.Context(), email, "Somebody", admin, "")
		if err != nil {
			t.Fatal(err)
		}
		return a
	}
	admin, ada := create("admin@example.test", true), create("ada@example.test", false)
	titles := func(who account.Account, want ...string) {
		t.Helper()
		l, _, err := n.notifications.Entries(t.Context(), kernel.Actor{ID: who.ID}, notification.Filter{})
		var got []string
		for _, e := range l {
			got = append(got, e.Title)
		}
		if err != nil || !slices.Equal(got, want) {
			t.Errorf("%s hears of %q (%v), want %q", who.Email, got, err, want)
		}
	}
	mails := func(want ...string) {
		t.Helper()
		if _, err := n.mails.Deliver(t.Context()); err != nil {
			t.Fatal(err)
		}
		if got := out.subjects(); !slices.Equal(got, want) {
			t.Errorf("mails %q, want %q", got, want)
		}
		out.sent = nil
	}

	n.Tell(t.Context(), account.Happened{What: account.Opened, Account: ada})
	n.BudgetLow(t.Context())
	titles(admin, "The tutor has used 80 % of its budget", "Somebody made an account")
	titles(ada)
	mails("admin@example.test: The tutor has used 80 % of its budget")

	// A letter with a link that undoes it was there already.
	n.Tell(t.Context(), account.Happened{What: account.Connected, Account: ada, Provider: "Google", Told: true})
	titles(ada, "Google opens your account")
	mails()

	answer := report.Update{Cursor: 5, Number: 7, Text: "Fixed.\n\nThank you <3"}
	for range 2 {
		if err := n.Answered(t.Context(), ada.ID, answer); err != nil {
			t.Fatal(err)
		}
	}
	if err := n.Answered(t.Context(), uuid.NewV7(), answer); err != nil {
		t.Errorf("somebody who is gone: %v", err)
	}
	mails("ada@example.test: Your report #7 was answered")

	if _, err := n.notifications.Choose(t.Context(), kernel.Actor{ID: ada.ID}, notification.Answers, notification.Way{Listed: true, Mail: notification.Daily}); err != nil {
		t.Fatal(err)
	}
	answer.Cursor++
	if err := n.Answered(t.Context(), ada.ID, answer); err != nil {
		t.Fatal(err)
	}
	mails()
	at = at.Add(2 * time.Hour)
	due, err := n.notifications.Due(t.Context())
	if err != nil || len(due) != 1 {
		t.Fatal(due, err)
	}
	// Both have looked before one of them was done.
	for range 2 {
		if err := n.sum(t.Context(), due[0]); err != nil {
			t.Fatal(err)
		}
	}
	mails("ada@example.test: Your report #7 was answered")
}

// Every letter says what it is for, and carries what it brings.
func TestLetters(t *testing.T) {
	seen := map[string]bool{}
	for says := account.ConfirmAddress; says <= account.GoogleConnected; says++ {
		l := account.Letter{Says: says, To: "ada@example.test", Link: "https://katalab.example.org/there#token", Idp: "Example ID"}
		brings := l.Link
		if says == account.CodeForGoogle || says == account.CodeForIdp {
			l.Link, l.Code, brings = "", "ABCDE-23456", "ABCDE-23456"
		}
		got := letter(l).Letter(paper.House{Name: "KataLab", Origin: "https://katalab.example.org"})
		if seen[got.Text] || !strings.Contains(got.Text, brings) || !strings.Contains(got.HTML, brings) || !strings.Contains(got.Text, notYou) {
			t.Errorf("letter %d: %s", says, got.Text)
		}
		seen[got.Text] = true
	}
}

// What somebody can choose has words, and nothing else has.
func TestEachKindHasItsWords(t *testing.T) {
	kinds := (&news{mails: &mail.Service{}}).offer().Kinds
	for _, k := range notification.Free() {
		if l := kinds[k]; l.Name == "" || l.Text == "" {
			t.Errorf("%s has no words", k)
		}
	}
	if len(kinds) != len(notification.Free()) {
		t.Errorf("%d kinds with words, %d to choose", len(kinds), len(notification.Free()))
	}
}

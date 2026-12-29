// Package notification is what people are told: a list in the app and mails, as
// each of them chose (docu/notifications.md). It knows no mail and no address: the
// wiring asks it to tell something, and writes the mail if it says so.
package notification

import (
	"context"
	"errors"
	"slices"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// News is what there is to tell.
type News struct {
	Kind Kind
	// Event names it, if several processes may notice it: it is kept once. Empty:
	// only one can.
	Event string
	Title string
	// Text is one sentence.
	Text string
	// Target is the page that it is about, as a path.
	Target string
}

// Entry is one line of somebody's list.
type Entry struct {
	News
	ID, Account uuid.UUID
	At          time.Time
	// Listed: it is in the list, and does not only wait for the mail of the day.
	Listed bool
	Read   bool
	// Daily: the mail of the day has yet to tell it.
	Daily bool
}

// Summary is what the mail of the day tells one person.
type Summary struct {
	Account uuid.UUID
	// Until is the hour that it is for. It tells what happened before.
	Until time.Time
	// Entries, the oldest first. None: they have read it all.
	Entries []Entry
}

// Filter selects a page of the list, newest first.
type Filter struct {
	OnlyNew bool
	// Before is the entry that the page starts after; zero for the first page.
	Before uuid.UUID
	Limit  int
}

// Store keeps the entries, and what people chose. Everything that somebody asks
// for themselves sees only what is the actor's.
type Store interface {
	Entries(ctx context.Context, actor kernel.Actor, f Filter) ([]Entry, error)
	// CountNew counts the listed ones that nobody has read.
	CountNew(ctx context.Context, actor kernel.Actor) (int64, error)
	MarkRead(ctx context.Context, actor kernel.Actor, ids []uuid.UUID, now time.Time) error
	// MarkReadUntil marks all up to this one; what came later stays new.
	MarkReadUntil(ctx context.Context, actor kernel.Actor, last uuid.UUID, now time.Time) error
	SaveWays(ctx context.Context, actor kernel.Actor, w Ways) error

	// Ways returns what goes for whoever chose nothing if this account did.
	Ways(ctx context.Context, account uuid.UUID) (Ways, error)
	// Keep adds an entry, unless its event is there already.
	Keep(ctx context.Context, e Entry) error
	// ForTheDay is what the mail of the day has yet to tell of the time before, by
	// account, the oldest first.
	ForTheDay(ctx context.Context, before time.Time) ([]Entry, error)
	// ToldTheDay: it has told them.
	ToldTheDay(ctx context.Context, account uuid.UUID, before time.Time) error
	// Forget drops what is older.
	Forget(ctx context.Context, before time.Time) error
}

const (
	// page is how many entries come at once.
	page = 40
	// kept is how long the list goes back.
	kept = 90 * 24 * time.Hour
	// hour is when the mail of the day goes out, in UTC: a morning in Europe.
	hour = 6 * time.Hour
)

// Service holds the use cases. None asks for a right: everybody has a list of their
// own and sees no other.
type Service struct {
	Store Store
	Now   kernel.Clock
	NewID kernel.IDs
}

// Tell writes news into somebody's list, or down for the mail of the day, as they
// chose. It returns whether a mail tells it now, also with an error: what guards an
// account has two ways, so that one of them is left.
func (s *Service) Tell(ctx context.Context, account uuid.UUID, n News) (mail bool, err error) {
	ways, unknown := s.Store.Ways(ctx, account)
	way := ways.Way(n.Kind)
	if way.Listed || way.Mail == Daily {
		err = s.Store.Keep(ctx, Entry{
			News: n, ID: s.NewID(), Account: account, At: s.Now(), Listed: way.Listed, Daily: way.Mail == Daily,
		})
	}
	return way.Mail == AtOnce, errors.Join(unknown, err)
}

// Entries returns a page of the list, and whether there is more.
func (s *Service) Entries(ctx context.Context, actor kernel.Actor, f Filter) (list []Entry, more bool, err error) {
	f.Limit = page + 1
	list, err = s.Store.Entries(ctx, actor, f)
	if len(list) > page {
		return list[:page], true, err
	}
	return list, false, err
}

// Count is the number at the bell.
func (s *Service) Count(ctx context.Context, actor kernel.Actor) (int64, error) {
	return s.Store.CountNew(ctx, actor)
}

// MarkRead marks these entries, and all up to until if that is not zero.
func (s *Service) MarkRead(ctx context.Context, actor kernel.Actor, ids []uuid.UUID, until uuid.UUID) error {
	if len(ids) > 0 {
		if err := s.Store.MarkRead(ctx, actor, ids, s.Now()); err != nil {
			return err
		}
	}
	if until == uuid.Nil() {
		return nil
	}
	return s.Store.MarkReadUntil(ctx, actor, until, s.Now())
}

// Ways are what somebody chose, or what goes for whoever chose nothing.
func (s *Service) Ways(ctx context.Context, actor kernel.Actor) (Ways, error) {
	return s.Store.Ways(ctx, actor.ID)
}

// ChoosePreset changes all kinds at once.
func (s *Service) ChoosePreset(ctx context.Context, actor kernel.Actor, p Preset) (Ways, error) {
	return s.change(ctx, actor, func(w Ways) (Ways, error) { return w.WithPreset(p) })
}

// Choose changes one kind.
func (s *Service) Choose(ctx context.Context, actor kernel.Actor, k Kind, way Way) (Ways, error) {
	return s.change(ctx, actor, func(w Ways) (Ways, error) { return w.With(k, way) })
}

func (s *Service) change(ctx context.Context, actor kernel.Actor, decide func(Ways) (Ways, error)) (Ways, error) {
	ways, err := s.Store.Ways(ctx, actor.ID)
	if err != nil {
		return Ways{}, err
	}
	if ways, err = decide(ways); err != nil {
		return Ways{}, err
	}
	return ways, s.Store.SaveWays(ctx, actor, ways)
}

// Due says whom the mail of the day has something to tell. Whoever sends it calls
// Told afterwards; until then the same comes again.
func (s *Service) Due(ctx context.Context) ([]Summary, error) {
	until := lastHour(s.Now())
	entries, err := s.Store.ForTheDay(ctx, until)
	var all []Summary
	for _, e := range entries {
		if len(all) == 0 || all[len(all)-1].Account != e.Account {
			all = append(all, Summary{Account: e.Account, Until: until})
		}
		// Nobody has to hear of what they have read. But what can never be silent
		// comes anyway: somebody else may have read it.
		if last := &all[len(all)-1]; !e.Read || !slices.Contains(e.Kind.Mails(), Never) {
			last.Entries = append(last.Entries, e)
		}
	}
	return all, err
}

// Told notes that a summary is on its way.
func (s *Service) Told(ctx context.Context, m Summary) error {
	return s.Store.ToldTheDay(ctx, m.Account, m.Until)
}

// Tidy drops what is over.
func (s *Service) Tidy(ctx context.Context) error {
	return s.Store.Forget(ctx, s.Now().Add(-kept))
}

// lastHour is the last time that the hour of the daily mail struck.
func lastHour(now time.Time) time.Time {
	return now.UTC().Add(-hour).Truncate(24 * time.Hour).Add(hour)
}

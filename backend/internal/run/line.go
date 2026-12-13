package run

import (
	"slices"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// The limits of the line. They keep the service fair, not safe; safety is
// the runner's work.
const (
	MaxWaiting   = 100
	MaxPerMinute = 30
)

// Ticket is one run in the line.
type Ticket struct {
	account uuid.UUID
	// runner is the place's runner, -1 while waiting.
	runner int
}

// Running reports whether the ticket has a place.
func (t *Ticket) Running() bool { return t.runner >= 0 }

type place struct {
	ready          bool
	capacity, used int
}

// Line decides who runs where and who waits. It is the aggregate of this
// module: every rule about order and fairness is in here, and it knows no
// clock and no lock.
type Line struct {
	runners []place
	waiting []*Ticket
	// active is the one run of each account.
	active map[uuid.UUID]*Ticket
	recent map[uuid.UUID][]time.Time
	swept  time.Time
}

// NewLine returns an empty line in front of n runners, none of them ready.
func NewLine(n int) *Line {
	return &Line{runners: make([]place, n), active: map[uuid.UUID]*Ticket{}, recent: map[uuid.UUID][]time.Time{}}
}

// SetRunner notes what a runner said about itself.
func (l *Line) SetRunner(i int, ready bool, capacity int) {
	l.runners[i].ready, l.runners[i].capacity = ready, capacity
}

// Ready reports whether any runner takes runs.
func (l *Line) Ready() bool {
	return slices.ContainsFunc(l.runners, func(p place) bool { return p.ready && p.capacity > 0 })
}

// Enter puts a run of the account into the line. An account has one run at
// most: the older one is returned and must be ended by the caller.
func (l *Line) Enter(account uuid.UUID, now time.Time) (t, replaced *Ticket, err error) {
	if !l.Ready() {
		return nil, nil, unavailable()
	}
	l.sweep(now)
	recent := within(l.recent[account], now)
	if len(recent) >= MaxPerMinute {
		return nil, nil, kernel.Fail(kernel.Exhausted, "more than %d runs in a minute; wait a moment", MaxPerMinute)
	}
	old := l.active[account]
	if len(l.waiting) >= MaxWaiting && (old == nil || old.Running()) {
		return nil, nil, kernel.Fail(kernel.Exhausted, "too many runs are waiting; try again in a moment")
	}
	if old != nil && !old.Running() {
		l.drop(old)
	}
	t = &Ticket{account: account, runner: -1}
	l.recent[account] = append(recent, now)
	l.active[account] = t
	l.waiting = append(l.waiting, t)
	return t, old, nil
}

// Next gives free places to the first in the line and returns who got one.
// The least busy runner comes first.
func (l *Line) Next() []*Ticket {
	var started []*Ticket
	for len(l.waiting) > 0 {
		best := -1
		for i, p := range l.runners {
			if p.ready && p.used < p.capacity && (best < 0 || p.used < l.runners[best].used) {
				best = i
			}
		}
		if best < 0 {
			break
		}
		t := l.waiting[0]
		l.waiting = l.waiting[1:]
		t.runner = best
		l.runners[best].used++
		started = append(started, t)
	}
	return started
}

// Leave ends a run, wherever it is. Leaving twice is fine.
func (l *Line) Leave(t *Ticket) {
	if t.Running() {
		l.runners[t.runner].used--
		t.runner = -1
	}
	l.drop(t)
	if l.active[t.account] == t {
		delete(l.active, t.account)
	}
}

// Position in the line, 1 is next; 0 if the ticket does not wait.
func (l *Line) Position(t *Ticket) int { return slices.Index(l.waiting, t) + 1 }

// Waiting is the length of the line.
func (l *Line) Waiting() int { return len(l.waiting) }

func (l *Line) drop(t *Ticket) {
	if i := slices.Index(l.waiting, t); i >= 0 {
		l.waiting = slices.Delete(l.waiting, i, i+1)
	}
}

// sweep forgets accounts that did nothing for a minute.
func (l *Line) sweep(now time.Time) {
	if now.Sub(l.swept) < time.Minute {
		return
	}
	l.swept = now
	for a, times := range l.recent {
		if len(within(times, now)) == 0 {
			delete(l.recent, a)
		}
	}
}

// within drops what is older than a minute.
func within(times []time.Time, now time.Time) []time.Time {
	for len(times) > 0 && now.Sub(times[0]) >= time.Minute {
		times = times[1:]
	}
	return times
}

func unavailable() error {
	return kernel.Fail(kernel.Unavailable, "running code is not available at the moment; try again later")
}

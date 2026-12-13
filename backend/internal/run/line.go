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
	MaxWaiting   = 100 // members
	MaxPerMinute = 30

	MaxGuestsWaiting     = 50
	MaxPerMinuteGuest    = 10
	MaxPerMinuteAddress  = 60 // all guests of one network address
	membersBeforeAGuest  = 3
	reservedForMembersBy = 4 // one place in so many
)

// Who asks for a run.
type Who struct {
	ID    uuid.UUID
	Guest bool
	// Address is the network address, for the limit of guests.
	Address string
}

// Ticket is one run in the line.
type Ticket struct {
	who Who
	// runner is the place's runner, -1 while waiting.
	runner int
	// takes is how long it will probably run.
	takes   time.Duration
	started time.Time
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
//
// Members go before guests. But a guest waits for three members at most, and
// guests never take all places.
type Line struct {
	runners []place
	members []*Ticket
	guests  []*Ticket
	running []*Ticket
	// passed is how many members got a place while a guest could have.
	passed int
	// active is the one run of each person.
	active map[uuid.UUID]*Ticket
	recent map[string][]time.Time
	swept  time.Time
}

// NewLine returns an empty line in front of n runners, none of them ready.
func NewLine(n int) *Line {
	return &Line{runners: make([]place, n), active: map[uuid.UUID]*Ticket{}, recent: map[string][]time.Time{}}
}

// SetRunner notes what a runner said about itself.
func (l *Line) SetRunner(i int, ready bool, capacity int) {
	l.runners[i].ready, l.runners[i].capacity = ready, capacity
}

// capacity is the number of places at the moment.
func (l *Line) capacity() int {
	n := 0
	for _, p := range l.runners {
		if p.ready {
			n += p.capacity
		}
	}
	return n
}

// Ready reports whether any runner takes runs.
func (l *Line) Ready() bool { return l.capacity() > 0 }

// guestPlaces is how many places guests may have at the same time.
func guestPlaces(capacity int) int {
	if capacity < 2 {
		return capacity
	}
	return capacity - max(1, (capacity+reservedForMembersBy-1)/reservedForMembersBy)
}

// Enter puts a run into the line. A person has one run at most: the older
// one is returned and must be ended by the caller. takes is how long it will
// probably run.
func (l *Line) Enter(who Who, takes time.Duration, now time.Time) (t, replaced *Ticket, err error) {
	if !l.Ready() {
		return nil, nil, unavailable()
	}
	l.sweep(now)
	old := l.active[who.ID]
	if err := l.refuse(who, old != nil && !old.Running(), now); err != nil {
		return nil, nil, err
	}
	if old != nil && !old.Running() {
		l.drop(old)
	}
	t = &Ticket{who: who, runner: -1, takes: takes}
	for _, k := range keys(who) {
		l.recent[k] = append(l.recent[k], now)
	}
	l.active[who.ID] = t
	q := l.queue(who)
	*q = append(*q, t)
	return t, old, nil
}

func (l *Line) queue(who Who) *[]*Ticket {
	if who.Guest {
		return &l.guests
	}
	return &l.members
}

// keys under which the runs of the last minute are counted.
func keys(who Who) []string {
	if who.Guest {
		return []string{who.ID.String(), "address " + who.Address}
	}
	return []string{who.ID.String()}
}

// refuse checks the limits. waits: the person already has a place in the
// line and only exchanges it.
func (l *Line) refuse(who Who, waits bool, now time.Time) error {
	mine, most, longest := len(within(l.recent[who.ID.String()], now)), MaxPerMinute, MaxWaiting
	if who.Guest {
		most, longest = MaxPerMinuteGuest, MaxGuestsWaiting
		if len(within(l.recent["address "+who.Address], now)) >= MaxPerMinuteAddress {
			return kernel.Fail(kernel.Exhausted, "more than %d runs in a minute from your network; wait a moment, or sign in", MaxPerMinuteAddress)
		}
	}
	if mine >= most {
		if who.Guest {
			return kernel.Fail(kernel.Exhausted, "more than %d runs in a minute; wait a moment. With an account it is %d", most, MaxPerMinute)
		}
		return kernel.Fail(kernel.Exhausted, "more than %d runs in a minute; wait a moment", most)
	}
	if !waits && len(*l.queue(who)) >= longest {
		return kernel.Fail(kernel.Exhausted, "too many runs are waiting; try again in a moment")
	}
	return nil
}

// order is the state the rule of the order works on. Next uses it on the
// real line, Forecast on an imagined one.
type order struct {
	members, guests []*Ticket
	guestsRunning   int
	guestPlaces     int
	passed          int
}

// take returns who gets the next free place, or nil.
func (o *order) take() *Ticket {
	guest := len(o.guests) > 0 && o.guestsRunning < o.guestPlaces
	if len(o.members) > 0 && !(guest && o.passed >= membersBeforeAGuest) {
		t := o.members[0]
		o.members = o.members[1:]
		if guest {
			o.passed++
		}
		return t
	}
	if !guest {
		return nil
	}
	t := o.guests[0]
	o.guests = o.guests[1:]
	o.guestsRunning++
	o.passed = 0
	return t
}

func (l *Line) order() order {
	o := order{members: l.members, guests: l.guests, guestPlaces: guestPlaces(l.capacity()), passed: l.passed}
	for _, t := range l.running {
		if t.who.Guest {
			o.guestsRunning++
		}
	}
	return o
}

// Next gives free places to who is next and returns who got one. The least
// busy runner comes first.
func (l *Line) Next(now time.Time) []*Ticket {
	var started []*Ticket
	o := l.order()
	for {
		best := -1
		for i, p := range l.runners {
			if p.ready && p.used < p.capacity && (best < 0 || p.used < l.runners[best].used) {
				best = i
			}
		}
		if best < 0 {
			break
		}
		t := o.take()
		if t == nil {
			break
		}
		t.runner, t.started = best, now
		l.runners[best].used++
		l.running = append(l.running, t)
		started = append(started, t)
	}
	l.members, l.guests, l.passed = slices.Clone(o.members), slices.Clone(o.guests), o.passed
	return started
}

// Leave ends a run, wherever it is. Leaving twice is fine.
func (l *Line) Leave(t *Ticket) {
	if t.Running() {
		l.runners[t.runner].used--
		t.runner = -1
		l.running = slices.DeleteFunc(l.running, func(x *Ticket) bool { return x == t })
	}
	l.drop(t)
	if l.active[t.who.ID] == t {
		delete(l.active, t.who.ID)
	}
}

// Outlook is what somebody who waits can expect.
type Outlook struct {
	// Position in the line, 1 is next; 0 for who does not wait.
	Position int
	// In is how long it will probably take until the run starts.
	In time.Duration
}

// Forecast plays the line on, as if nobody else came and every run took as
// long as expected. Who cannot get a place this way is missing.
func (l *Line) Forecast(now time.Time) map[*Ticket]Outlook {
	type job struct {
		ends  time.Time
		guest bool
	}
	var jobs []job
	for _, t := range l.running {
		// One that takes longer than expected may end any moment.
		jobs = append(jobs, job{later(t.started.Add(t.takes), now), t.who.Guest})
	}
	o, free := l.order(), l.capacity()-len(l.running)
	at, list := now, map[*Ticket]Outlook{}
	for len(o.members)+len(o.guests) > 0 {
		if free > 0 {
			if t := o.take(); t != nil {
				free--
				list[t] = Outlook{Position: len(list) + 1, In: at.Sub(now)}
				jobs = append(jobs, job{at.Add(t.takes), t.who.Guest})
				continue
			}
		}
		if len(jobs) == 0 {
			break
		}
		first := 0
		for i, j := range jobs {
			if j.ends.Before(jobs[first].ends) {
				first = i
			}
		}
		at = later(at, jobs[first].ends)
		if jobs[first].guest {
			o.guestsRunning--
		}
		jobs = slices.Delete(jobs, first, first+1)
		free++
	}
	return list
}

func later(a, b time.Time) time.Time {
	if a.After(b) {
		return a
	}
	return b
}

// Waiting is the length of the line.
func (l *Line) Waiting() int { return len(l.members) + len(l.guests) }

func (l *Line) drop(t *Ticket) {
	q := l.queue(t.who)
	*q = slices.DeleteFunc(*q, func(x *Ticket) bool { return x == t })
}

// sweep forgets who did nothing for a minute.
func (l *Line) sweep(now time.Time) {
	if now.Sub(l.swept) < time.Minute {
		return
	}
	l.swept = now
	for k, times := range l.recent {
		if len(within(times, now)) == 0 {
			delete(l.recent, k)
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

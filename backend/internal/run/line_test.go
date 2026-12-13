package run

import (
	"fmt"
	"slices"
	"testing"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

var noon = time.Date(2026, 12, 13, 12, 0, 0, 0, time.UTC)

func line(capacity ...int) *Line {
	l := NewLine(len(capacity))
	for i, c := range capacity {
		l.SetRunner(i, true, c)
	}
	return l
}

func member() Who { return Who{ID: uuid.New()} }
func guest() Who  { return Who{ID: uuid.New(), Guest: true, Address: uuid.New().String()} }

func enter(t *testing.T, l *Line, who Who) *Ticket {
	t.Helper()
	k, _, err := l.Enter(who, 2*time.Second, noon)
	if err != nil {
		t.Fatal(err)
	}
	return k
}

func TestFirstComeFirstServed(t *testing.T) {
	l := line(1)
	a, b, c := enter(t, l, member()), enter(t, l, member()), enter(t, l, member())
	if got := l.Next(noon); len(got) != 1 || got[0] != a {
		t.Fatalf("started %v", got)
	}
	if f := l.Forecast(noon); f[b] != (Outlook{1, 2 * time.Second}) || f[c] != (Outlook{2, 4 * time.Second}) || f[a].Position != 0 {
		t.Fatalf("%+v %+v", f[b], f[c])
	}
	if l.Next(noon) != nil {
		t.Fatal("more places than there are")
	}
	l.Leave(b) // gives up waiting
	l.Leave(a)
	l.Leave(a) // twice does not free a second place
	if got := l.Next(noon); len(got) != 1 || got[0] != c {
		t.Fatalf("started %v", got)
	}
	enter(t, l, member())
	if l.Next(noon) != nil {
		t.Fatal("more places than there are")
	}
}

func TestOneRunPerPerson(t *testing.T) {
	for _, me := range []Who{member(), guest()} {
		l := line(1)
		first := enter(t, l, me)
		l.Next(noon)
		second, replaced, _ := l.Enter(me, time.Second, noon)
		if replaced != first || !first.Running() {
			t.Fatal("the running one is to be ended by its owner")
		}
		third, replaced, _ := l.Enter(me, time.Second, noon)
		if replaced != second || l.Waiting() != 1 {
			t.Fatalf("%d wait", l.Waiting())
		}
		l.Leave(first)
		l.Leave(second)
		if got := l.Next(noon); len(got) != 1 || got[0] != third || l.active[me.ID] != third {
			t.Fatalf("started %v", got)
		}
	}
}

func TestLimits(t *testing.T) {
	for _, c := range []struct {
		who             func() Who
		minute, waiting int
	}{{member, MaxPerMinute, MaxWaiting}, {guest, MaxPerMinuteGuest, MaxGuestsWaiting}} {
		l, me := line(1), c.who()
		for range c.minute {
			l.Leave(enter(t, l, me))
		}
		if _, _, err := l.Enter(me, 0, noon.Add(59*time.Second)); !kernel.Is(err, kernel.Exhausted) {
			t.Errorf("run %d in a minute: %v", c.minute+1, err)
		}
		enter(t, l, c.who()) // others are not affected
		if _, _, err := l.Enter(me, 0, noon.Add(time.Minute)); err != nil {
			t.Errorf("a minute later: %v", err)
		}

		l = line(1)
		enter(t, l, c.who())
		l.Next(noon)
		var last Who
		for range c.waiting {
			last = c.who()
			enter(t, l, last)
		}
		if _, _, err := l.Enter(c.who(), 0, noon); !kernel.Is(err, kernel.Exhausted) {
			t.Errorf("full line: %v", err)
		}
		if _, _, err := l.Enter(last, 0, noon); err != nil || l.Waiting() != c.waiting {
			t.Errorf("who already waits may send a newer one: %v", err)
		}
		if c.waiting == MaxGuestsWaiting {
			enter(t, l, member()) // a full line of guests is no concern of members
		}
	}

	// Many browsers behind one address.
	l := line(1)
	for i := range MaxPerMinuteAddress + 1 {
		g := guest()
		g.Address = "same"
		k, _, err := l.Enter(g, 0, noon)
		if i == MaxPerMinuteAddress {
			if !kernel.Is(err, kernel.Exhausted) {
				t.Errorf("address without limit: %v", err)
			}
			break
		}
		if err != nil {
			t.Fatal(err)
		}
		l.Leave(k)
	}
}

func TestRunners(t *testing.T) {
	l := NewLine(2)
	if _, _, err := l.Enter(member(), 0, noon); !kernel.Is(err, kernel.Unavailable) {
		t.Errorf("no runner: %v", err)
	}
	l = line(2, 2)
	for range 5 {
		enter(t, l, member())
	}
	got := l.Next(noon)
	if len(got) != 4 || l.runners[0].used != 2 || l.runners[1].used != 2 || got[0].runner == got[1].runner {
		t.Fatalf("not spread: %+v", l.runners)
	}
	// One is lost: nothing new goes there, also when its runs have ended.
	l.SetRunner(0, false, 0)
	for _, k := range slices.Clone(got) {
		if k.runner == 0 {
			l.Leave(k)
		}
	}
	if l.Next(noon) != nil {
		t.Error("a lost runner got a run")
	}
	l.SetRunner(0, true, 2)
	if len(l.Next(noon)) != 1 {
		t.Error("the runner is back, but the line stands still")
	}
}

func TestForgets(t *testing.T) {
	l := line(1)
	l.Leave(enter(t, l, guest()))
	if _, _, err := l.Enter(member(), 0, noon.Add(2*time.Minute)); err != nil || len(l.recent) != 1 {
		t.Errorf("%d keys remembered, %v", len(l.recent), err)
	}
}

func TestGuestPlaces(t *testing.T) {
	for capacity, want := range map[int]int{0: 0, 1: 1, 2: 1, 3: 2, 4: 3, 5: 3, 8: 6, 16: 12} {
		if got := guestPlaces(capacity); got != want {
			t.Errorf("of %d places guests get %d, want %d", capacity, got, want)
		}
	}
}

// play runs the line until it is empty and returns the order, "m" and "g".
func play(l *Line, tick func(step int)) string {
	var order string
	for step := 0; l.Waiting()+len(l.running) > 0 && step < 1000; step++ {
		for _, t := range l.Next(noon) {
			order += map[bool]string{true: "g", false: "m"}[t.who.Guest]
		}
		if len(l.running) > 0 {
			l.Leave(l.running[0])
		}
		if tick != nil {
			tick(step)
		}
	}
	return order
}

func TestMembersBeforeGuests(t *testing.T) {
	l := line(1)
	for range 2 {
		enter(t, l, guest())
	}
	for range 7 {
		enter(t, l, member())
	}
	if got := play(l, nil); got != "mmmgmmmgm" {
		t.Errorf("order %s", got)
	}

	// Members without a break: every guest gets through (SC-003).
	l = line(1)
	for range 5 {
		enter(t, l, guest())
	}
	enter(t, l, member())
	got := play(l, func(step int) {
		if step < 40 {
			enter(t, l, member())
		}
	})
	if got[:20] != "mmmgmmmgmmmgmmmgmmmg" {
		t.Errorf("order %s", got)
	}
}

func TestGuestsLeaveRoom(t *testing.T) {
	l := line(8)
	for range 20 {
		enter(t, l, guest())
	}
	if got := l.Next(noon); len(got) != 6 {
		t.Fatalf("%d guests got a place", len(got))
	}
	// Members find the other two at once, and that is no passing.
	enter(t, l, member())
	enter(t, l, member())
	if got := l.Next(noon); len(got) != 2 || l.passed != 0 {
		t.Fatalf("%d members got a place, %d passed", len(got), l.passed)
	}
}

// The forecast must say what then happens, if every run takes as long as
// expected.
func TestForecast(t *testing.T) {
	for _, capacity := range []int{1, 2, 3, 8} {
		t.Run(fmt.Sprint(capacity), func(t *testing.T) {
			l := line(capacity)
			all := map[*Ticket]string{}
			for i := range 30 {
				who := member()
				if i%3 != 0 {
					who = guest()
				}
				k, _, err := l.Enter(who, time.Duration(1+i%4)*time.Second, noon)
				if err != nil {
					t.Fatal(err)
				}
				all[k] = fmt.Sprint(i)
			}
			l.Next(noon)
			said := l.Forecast(noon)
			if len(said) != l.Waiting() {
				t.Fatalf("%d of %d have an outlook", len(said), l.Waiting())
			}
			now, place := noon, 0
			for l.Waiting() > 0 {
				next := slices.MinFunc(l.running, func(a, b *Ticket) int { return a.started.Add(a.takes).Compare(b.started.Add(b.takes)) })
				now = next.started.Add(next.takes)
				l.Leave(next)
				for _, k := range l.Next(now) {
					place++
					if want := (Outlook{place, now.Sub(noon)}); said[k] != want {
						t.Errorf("ticket %s: said %+v, was %+v", all[k], said[k], want)
					}
				}
			}
		})
	}
	// A run that takes longer than expected does not make it negative.
	l := line(1)
	enter(t, l, member())
	l.Next(noon)
	k := enter(t, l, member())
	if f := l.Forecast(noon.Add(time.Minute)); f[k].In != 0 {
		t.Errorf("%+v", f[k])
	}
}

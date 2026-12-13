package run

import (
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

func enter(t *testing.T, l *Line, account uuid.UUID) *Ticket {
	t.Helper()
	k, _, err := l.Enter(account, noon)
	if err != nil {
		t.Fatal(err)
	}
	return k
}

func TestFirstComeFirstServed(t *testing.T) {
	l := line(1)
	a, b, c := enter(t, l, uuid.New()), enter(t, l, uuid.New()), enter(t, l, uuid.New())
	if got := l.Next(); len(got) != 1 || got[0] != a || l.Position(b) != 1 || l.Position(c) != 2 {
		t.Fatalf("started %v, b at %d, c at %d", got, l.Position(b), l.Position(c))
	}
	if l.Next() != nil {
		t.Fatal("more places than there are")
	}
	l.Leave(b) // gives up waiting
	l.Leave(a)
	l.Leave(a) // twice does not free a second place
	if got := l.Next(); len(got) != 1 || got[0] != c {
		t.Fatalf("started %v", got)
	}
	enter(t, l, uuid.New())
	if l.Next() != nil {
		t.Fatal("more places than there are")
	}
}

func TestOneRunPerAccount(t *testing.T) {
	l, me := line(1), uuid.New()
	first := enter(t, l, me)
	l.Next()
	second, replaced, _ := l.Enter(me, noon)
	if replaced != first || !first.Running() {
		t.Fatal("the running one is to be ended by its owner")
	}
	third, replaced, _ := l.Enter(me, noon)
	if replaced != second || l.Waiting() != 1 {
		t.Fatalf("%d wait", l.Waiting())
	}
	l.Leave(first)
	l.Leave(second)
	if got := l.Next(); len(got) != 1 || got[0] != third || l.active[me] != third {
		t.Fatalf("started %v", got)
	}
}

func TestLimits(t *testing.T) {
	l, me := line(1), uuid.New()
	for range MaxPerMinute {
		l.Leave(enter(t, l, me))
	}
	if _, _, err := l.Enter(me, noon.Add(59*time.Second)); !kernel.Is(err, kernel.Exhausted) {
		t.Errorf("run %d in a minute: %v", MaxPerMinute+1, err)
	}
	enter(t, l, uuid.New()) // others are not affected
	if _, _, err := l.Enter(me, noon.Add(time.Minute)); err != nil {
		t.Errorf("a minute later: %v", err)
	}

	l = line(1)
	enter(t, l, uuid.New())
	l.Next()
	var last uuid.UUID
	for range MaxWaiting {
		last = uuid.New()
		enter(t, l, last)
	}
	if _, _, err := l.Enter(uuid.New(), noon); !kernel.Is(err, kernel.Exhausted) {
		t.Errorf("full line: %v", err)
	}
	if _, _, err := l.Enter(last, noon); err != nil || l.Waiting() != MaxWaiting {
		t.Errorf("who already waits may send a newer one: %v", err)
	}
}

func TestRunners(t *testing.T) {
	l := NewLine(2)
	if _, _, err := l.Enter(uuid.New(), noon); !kernel.Is(err, kernel.Unavailable) {
		t.Errorf("no runner: %v", err)
	}
	l = line(2, 2)
	for range 5 {
		enter(t, l, uuid.New())
	}
	got := l.Next()
	if len(got) != 4 || l.runners[0].used != 2 || l.runners[1].used != 2 || got[0].runner == got[1].runner {
		t.Fatalf("not spread: %+v", l.runners)
	}
	// One is lost: nothing new goes there, also when its runs have ended.
	l.SetRunner(0, false, 0)
	for _, k := range got {
		if k.runner == 0 {
			l.Leave(k)
		}
	}
	if l.Next() != nil {
		t.Error("a lost runner got a run")
	}
	l.SetRunner(0, true, 2)
	if len(l.Next()) != 1 {
		t.Error("the runner is back, but the line stands still")
	}
}

func TestForgets(t *testing.T) {
	l := line(1)
	l.Leave(enter(t, l, uuid.New()))
	if _, _, err := l.Enter(uuid.New(), noon.Add(2*time.Minute)); err != nil || len(l.recent) != 1 {
		t.Errorf("%d accounts remembered, %v", len(l.recent), err)
	}
}

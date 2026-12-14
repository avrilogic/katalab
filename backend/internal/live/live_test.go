package live_test

import (
	"testing"
	"uuid"

	"katalab/internal/kernel"
	"katalab/internal/live"
)

func member() kernel.Actor { return kernel.Actor{ID: uuid.NewV7()} }

func event(v int64) live.Event {
	return live.Event{Work: &live.Work{Exercise: "rustlings/if1", Version: v}}
}

func TestEachPageOfTheAccountHearsIt(t *testing.T) {
	h := live.New(live.MaxWatchers)
	me, other := member(), member()
	laptop, _ := h.Watch(me)
	desktop, _ := h.Watch(me)
	stranger, _ := h.Watch(other)
	h.Publish(me.ID, event(3))
	for _, w := range []*live.Watcher{laptop, desktop} {
		if e := <-w.Events; e.Work.Version != 3 {
			t.Errorf("got %+v", e.Work)
		}
	}
	select {
	case e := <-stranger.Events:
		t.Errorf("another account heard %+v", e.Work)
	default:
	}
}

func TestGuestsDoNotWatch(t *testing.T) {
	h := live.New(live.MaxWatchers)
	for _, a := range []kernel.Actor{{Guest: true, ID: uuid.NewV7()}, {}} {
		if _, err := h.Watch(a); !kernel.Is(err, kernel.Precondition) {
			t.Errorf("%+v: %v", a, err)
		}
	}
}

func TestPagesPerAccountAreLimited(t *testing.T) {
	h := live.New(2)
	me := member()
	a, _ := h.Watch(me)
	if _, err := h.Watch(me); err != nil {
		t.Fatal(err)
	}
	if _, err := h.Watch(me); !kernel.Is(err, kernel.Exhausted) {
		t.Fatalf("third page: %v", err)
	}
	a.Stop()
	a.Stop()
	if _, err := h.Watch(me); err != nil {
		t.Fatalf("after one has gone: %v", err)
	}
	if _, err := h.Watch(member()); err != nil {
		t.Fatalf("other account: %v", err)
	}
}

func TestASlowPageIsLetGo(t *testing.T) {
	h := live.New(live.MaxWatchers)
	me := member()
	slow, _ := h.Watch(me)
	for v := range int64(live.Backlog + 1) {
		h.Publish(me.ID, event(v))
	}
	n := 0
	for range slow.Events {
		n++
	}
	if n != live.Backlog {
		t.Errorf("got %d events before the end, want %d", n, live.Backlog)
	}
	if h.Watching(me.ID) != 0 {
		t.Error("the slow page is still counted")
	}
	slow.Stop()
}

func TestClosingEndsEveryPage(t *testing.T) {
	h := live.New(live.MaxWatchers)
	me := member()
	w, _ := h.Watch(me)
	h.Close()
	if _, open := <-w.Events; open {
		t.Error("still open")
	}
	if _, err := h.Watch(me); !kernel.Is(err, kernel.Unavailable) {
		t.Errorf("after closing: %v", err)
	}
	w.Stop()
}

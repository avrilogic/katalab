package run

import (
	"context"
	"errors"
	"slices"
	"sync"
	"testing"
	"testing/synctest"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

type all struct{}

func (all) Exercise(id string) (Exercise, bool) { return Exercise{ID: id}, id != "none" }

// timed is a runner whose jobs take a second. The real one is tested through
// the contract.
type timed struct {
	capacity int
	down     bool

	mu            sync.Mutex
	active, most  int
	done, stopped int
}

func (r *timed) Status(context.Context) (Status, error) {
	if r.down {
		return Status{}, errors.New("down")
	}
	return Status{Ready: true, Capacity: r.capacity}, nil
}

func (r *timed) Check(ctx context.Context, _ Job) (Result, error) {
	r.mu.Lock()
	r.active++
	r.most = max(r.most, r.active)
	r.mu.Unlock()
	defer func() { r.mu.Lock(); r.active--; r.mu.Unlock() }()
	select {
	case <-ctx.Done():
		r.stopped++
		return Result{}, ctx.Err()
	case <-time.After(time.Second):
	}
	if r.down {
		return Result{}, errors.New("connection reset")
	}
	r.done++
	return Result{Verdict: "solved"}, nil
}

// book remembers the finished runs and what was solved.
type book struct {
	mu   sync.Mutex
	runs int
	list []string
}

func (b *book) Ran(_ context.Context, _ kernel.Actor, exercise string, solved bool, _ string) error {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.runs++
	if solved {
		b.list = append(b.list, exercise)
	}
	return nil
}

func quiet(Outlook) error { return nil }

func someone() kernel.Actor { return kernel.Actor{ID: uuid.New()} }

func TestEverybodyGetsAnAnswer(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		a, b := &timed{capacity: 2}, &timed{capacity: 1}
		s := New(all{}, &book{}, []Runner{a, b}, time.Now)
		var wg sync.WaitGroup
		for range 20 {
			wg.Go(func() {
				var seen []Outlook
				res, err := s.Check(t.Context(), someone(), "", "x", "x", "", false, func(o Outlook) error { seen = append(seen, o); return nil })
				if err != nil || res.Verdict != "solved" {
					t.Error(res, err)
				}
				if seen[len(seen)-1] != (Outlook{}) || !slices.IsSortedFunc(seen, func(x, y Outlook) int { return y.Position - x.Position }) {
					t.Errorf("outlooks %v", seen)
				}
			})
		}
		wg.Wait()
		if a.most != 2 || b.most != 1 || a.done+b.done != 20 {
			t.Errorf("a %d at once, b %d, %d done", a.most, b.most, a.done+b.done)
		}
		if len(s.entries) != 0 || len(s.line.active) != 0 || s.Waiting() != 0 {
			t.Error("something is left in the line")
		}
	})
}

func TestNewerRunReplaces(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		r := &timed{capacity: 1}
		solved := &book{}
		s, me := New(all{}, solved, []Runner{r}, time.Now), someone()
		old := make(chan error, 1)
		go func() {
			_, err := s.Check(t.Context(), me, "", "x", "x", "", false, quiet)
			old <- err
		}()
		synctest.Wait()
		if _, err := s.Check(t.Context(), me, "", "x", "y", "", false, quiet); err != nil {
			t.Error(err)
		}
		if err := <-old; !kernel.Is(err, kernel.Conflict) || r.stopped != 1 {
			t.Errorf("the older run: %v, %d stopped", err, r.stopped)
		}
		if !slices.Equal(solved.list, []string{"x"}) || solved.runs != 1 {
			t.Errorf("noted as solved: %q, %d runs; a replaced run is no run", solved.list, solved.runs)
		}
	})
}

func TestLostRunner(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		a, b := &timed{capacity: 1}, &timed{capacity: 1}
		s := New(all{}, &book{}, []Runner{a, b}, time.Now)
		var wg sync.WaitGroup
		var mu sync.Mutex
		lost := 0
		for range 6 {
			wg.Go(func() {
				if _, err := s.Check(t.Context(), someone(), "", "x", "x", "", false, quiet); kernel.Is(err, kernel.Unavailable) {
					mu.Lock()
					lost++
					mu.Unlock()
				} else if err != nil {
					t.Error(err)
				}
			})
		}
		synctest.Wait()
		a.down = true
		wg.Wait()
		if lost != 1 || b.done != 5 {
			t.Errorf("%d lost, the other runner did %d", lost, b.done)
		}

		// Both down: who waits is told, and who comes is refused.
		time.Sleep(time.Minute)
		for range 3 {
			wg.Go(func() {
				if _, err := s.Check(t.Context(), someone(), "", "x", "x", "", false, quiet); !kernel.Is(err, kernel.Unavailable) {
					t.Error(err)
				}
			})
		}
		synctest.Wait()
		b.down = true
		wg.Wait()
		a.down = false
		if _, err := s.Check(t.Context(), someone(), "", "x", "x", "", false, quiet); err != nil {
			t.Errorf("a runner is back: %v", err)
		}
	})
}

func TestCallerLeaves(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		r := &timed{capacity: 1}
		s := New(all{}, &book{}, []Runner{r}, time.Now)
		for _, after := range []time.Duration{100 * time.Millisecond, 200 * time.Millisecond} {
			ctx, cancel := context.WithTimeout(t.Context(), after)
			defer cancel()
			go func() { _, _ = s.Check(ctx, someone(), "", "x", "x", "", false, quiet) }()
		}
		time.Sleep(300 * time.Millisecond)
		synctest.Wait()
		if len(s.entries) != 0 || r.active != 0 {
			t.Errorf("%d entries, %d active", len(s.entries), r.active)
		}
	})
}

func TestRefusals(t *testing.T) {
	s := New(all{}, &book{}, []Runner{&timed{capacity: 1}}, time.Now)
	for name, c := range map[string]struct {
		exercise, source string
		kind             kernel.Kind
	}{
		"exercise": {"none", "x", kernel.NotFound},
		"empty":    {"x", " ", kernel.Invalid},
		"large":    {"x", string(make([]byte, MaxSource+1)), kernel.Invalid},
		"binary":   {"x", "\xff", kernel.Invalid},
	} {
		if _, err := s.Check(t.Context(), someone(), "", c.exercise, c.source, "", false, quiet); !kernel.Is(err, c.kind) {
			t.Errorf("%s: %v", name, err)
		}
	}
	if _, err := New(all{}, &book{}, nil, time.Now).Check(t.Context(), someone(), "", "x", "x", "", false, quiet); !kernel.Is(err, kernel.Unavailable) {
		t.Errorf("no runner at all: %v", err)
	}
}

// With members and guests mixed the estimate has to be right, as every run
// here takes a second (SC-004).
func TestEstimate(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		s := New(all{}, &book{}, []Runner{&timed{capacity: 3}}, time.Now)
		for range 3 { // learns how long it takes
			if _, err := s.Check(t.Context(), someone(), "", "x", "x", "", false, quiet); err != nil {
				t.Fatal(err)
			}
		}
		var wg sync.WaitGroup
		for i := range 30 {
			time.Sleep(time.Millisecond)
			who := someone()
			who.Guest = i%2 == 0
			synctest.Wait()
			wg.Go(func() {
				start, last := time.Now(), Outlook{}
				_, err := s.Check(t.Context(), who, "", "x", "x", "", false, func(o Outlook) error {
					// The last word before the start, a second ago at most.
					if o.Position == 0 && last.In > time.Second {
						t.Errorf("started after %s, but %s were left", time.Since(start), last.In)
					}
					last = o
					return nil
				})
				if err != nil {
					t.Error(err)
				}
			})
		}
		wg.Wait()
	})
}

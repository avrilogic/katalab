package account

import (
	"sync"
	"time"
)

const (
	maxFailures   = 10
	failureWindow = 15 * time.Minute
)

// Quota allows something so many times in a while. Like Throttle it lives in
// memory.
type Quota struct {
	Max    int
	Window time.Duration

	mu      sync.Mutex
	taken   map[string][]time.Time
	cleaned time.Time
}

// Take reports whether key may once more, and counts it if so.
func (q *Quota) Take(key string, now time.Time) bool {
	q.mu.Lock()
	defer q.mu.Unlock()
	fresh := func(list []time.Time) []time.Time {
		for len(list) > 0 && now.Sub(list[0]) >= q.Window {
			list = list[1:]
		}
		return list
	}
	if q.taken == nil {
		q.taken = map[string][]time.Time{}
	}
	if now.Sub(q.cleaned) >= time.Minute {
		q.cleaned = now
		for k, list := range q.taken {
			if len(fresh(list)) == 0 {
				delete(q.taken, k)
			}
		}
	}
	list := fresh(q.taken[key])
	if len(list) >= q.Max {
		return false
	}
	q.taken[key] = append(list, now)
	return true
}

// Throttle stops guessing: after ten failed sign-ins for the same e-mail from
// the same address, further ones wait until the window has passed. It lives
// in memory because the service is one process; a restart forgets it.
type Throttle struct {
	mu      sync.Mutex
	fails   map[string][]time.Time
	cleaned time.Time
}

func (t *Throttle) recent(key string, now time.Time) []time.Time {
	list := t.fails[key]
	for len(list) > 0 && now.Sub(list[0]) >= failureWindow {
		list = list[1:]
	}
	return list
}

// Blocked reports whether key has to wait.
func (t *Throttle) Blocked(key string, now time.Time) bool {
	t.mu.Lock()
	defer t.mu.Unlock()
	return len(t.recent(key, now)) >= maxFailures
}

// Failed notes a failed sign-in. Once a minute it drops keys whose window has
// passed; on every call, made-up e-mails would make it slower and slower.
func (t *Throttle) Failed(key string, now time.Time) {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.fails == nil {
		t.fails = map[string][]time.Time{}
	}
	if now.Sub(t.cleaned) >= time.Minute {
		t.cleaned = now
		for k := range t.fails {
			if len(t.recent(k, now)) == 0 {
				delete(t.fails, k)
			}
		}
	}
	t.fails[key] = append(t.recent(key, now), now)
}

// Succeeded forgets the failures of key.
func (t *Throttle) Succeeded(key string) {
	t.mu.Lock()
	defer t.mu.Unlock()
	delete(t.fails, key)
}

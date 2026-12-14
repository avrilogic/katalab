// Package live tells the open pages of an account what changed on another
// one. It keeps nothing: a page that was away reads again what it shows.
package live

import (
	"sync"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Event is one change. Exactly one field is set.
type Event struct {
	Work *Work
}

// Work is the code and state of one exercise after a change.
type Work struct {
	Exercise string
	Source   string
	Version  int64
	// State is "untouched", "started" or "solved".
	State     string
	ChangedAt time.Time
}

// Defaults of a Hub.
const (
	// MaxWatchers per account: tabs on a few devices.
	MaxWatchers = 16
	// Backlog is how many events wait for a slow page before it is let go.
	Backlog = 64
)

// Hub hands each event to the pages of its account. The zero value is not
// usable; take New.
type Hub struct {
	mu       sync.Mutex
	watchers map[uuid.UUID]map[*Watcher]struct{}
	closed   bool
	max      int
}

// New returns a hub with room for max pages per account.
func New(max int) *Hub {
	return &Hub{watchers: map[uuid.UUID]map[*Watcher]struct{}{}, max: max}
}

// Watcher is one page. Its channel is closed when the page has to come
// again: it fell behind, or the service stops.
type Watcher struct {
	Events  <-chan Event
	events  chan Event
	account uuid.UUID
	hub     *Hub
}

// Watch starts a watcher for the actor. Stop it when the page is gone.
func (h *Hub) Watch(actor kernel.Actor) (*Watcher, error) {
	if actor.Guest || actor.ID == uuid.Nil() {
		return nil, kernel.Fail(kernel.Precondition, "only members are kept in step across devices")
	}
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.closed {
		return nil, kernel.Fail(kernel.Unavailable, "the service is restarting; try again in a moment")
	}
	mine := h.watchers[actor.ID]
	if len(mine) >= h.max {
		return nil, kernel.Fail(kernel.Exhausted, "too many pages of your account are open; close some")
	}
	if mine == nil {
		mine = map[*Watcher]struct{}{}
		h.watchers[actor.ID] = mine
	}
	c := make(chan Event, Backlog)
	w := &Watcher{Events: c, events: c, account: actor.ID, hub: h}
	mine[w] = struct{}{}
	return w, nil
}

// Stop ends the watcher. Stopping twice does nothing.
func (w *Watcher) Stop() {
	w.hub.mu.Lock()
	defer w.hub.mu.Unlock()
	w.hub.drop(w)
}

// drop needs the lock.
func (h *Hub) drop(w *Watcher) {
	mine := h.watchers[w.account]
	if _, ok := mine[w]; !ok {
		return
	}
	delete(mine, w)
	if len(mine) == 0 {
		delete(h.watchers, w.account)
	}
	close(w.events)
}

// Publish hands e to every page of the account. It never waits: a page that
// cannot keep up is let go and reads everything again when it comes back.
func (h *Hub) Publish(account uuid.UUID, e Event) {
	h.mu.Lock()
	defer h.mu.Unlock()
	for w := range h.watchers[account] {
		select {
		case w.events <- e:
		default:
			h.drop(w)
		}
	}
}

// Watching is how many pages of the account watch.
func (h *Hub) Watching(account uuid.UUID) int {
	h.mu.Lock()
	defer h.mu.Unlock()
	return len(h.watchers[account])
}

// Close lets every page go and takes no new ones, so that the service can
// stop without waiting for them.
func (h *Hub) Close() {
	h.mu.Lock()
	defer h.mu.Unlock()
	h.closed = true
	for _, mine := range h.watchers {
		for w := range mine {
			h.drop(w)
		}
	}
}

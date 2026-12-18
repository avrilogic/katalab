package report

import (
	"sync"
	"time"
)

type limit struct {
	key string
	max int
}

// quota counts reports per key over the last hour, in memory: the service is
// one process, and a restart may forget it.
type quota struct {
	mu    sync.Mutex
	taken map[string][]time.Time
}

// take counts one report under every key, or under none if one is used up.
func (q *quota) take(limits []limit, now time.Time) bool {
	q.mu.Lock()
	defer q.mu.Unlock()
	if q.taken == nil {
		q.taken = map[string][]time.Time{}
	}
	// Reports are rare, so going through all keys costs nothing.
	for k, list := range q.taken {
		for len(list) > 0 && now.Sub(list[0]) >= time.Hour {
			list = list[1:]
		}
		if q.taken[k] = list; len(list) == 0 {
			delete(q.taken, k)
		}
	}
	for _, l := range limits {
		if len(q.taken[l.key]) >= l.max {
			return false
		}
	}
	for _, l := range limits {
		q.taken[l.key] = append(q.taken[l.key], now)
	}
	return true
}

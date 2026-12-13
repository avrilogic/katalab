package account_test

import (
	"testing"
	"time"

	"katalab/internal/account"
)

func TestThrottle(t *testing.T) {
	var th account.Throttle
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	for i := range 10 {
		if th.Blocked("a", now) {
			t.Fatalf("blocked after %d failures", i)
		}
		th.Failed("a", now.Add(time.Duration(i)*time.Second))
	}
	if !th.Blocked("a", now.Add(time.Minute)) || th.Blocked("b", now) {
		t.Error("ten failures block this key and no other")
	}
	if th.Blocked("a", now.Add(15*time.Minute)) {
		t.Error("the block must end with the window")
	}
	th.Succeeded("a")
	if th.Blocked("a", now.Add(time.Minute)) {
		t.Error("a success forgets the failures")
	}
}

// Keys are dropped when their window has passed, not while it runs.
func TestThrottleForgets(t *testing.T) {
	var th account.Throttle
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	for range 10 {
		th.Failed("a", now)
	}
	th.Failed("b", now.Add(2*time.Minute))
	if !th.Blocked("a", now.Add(2*time.Minute)) {
		t.Error("cleaning up must not free a blocked key")
	}
	th.Failed("b", now.Add(time.Hour))
	if th.Blocked("a", now) {
		t.Error("a key whose window has passed must be gone")
	}
}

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

// What Google says about the address, by its own rule.
func TestGoogleSpeaksForAddress(t *testing.T) {
	for _, c := range []struct {
		who  account.Identity
		want bool
	}{
		{account.Identity{Email: "a@gmail.com", Verified: true}, true},
		{account.Identity{Email: "A@Gmail.COM", Verified: true}, true},
		{account.Identity{Email: "a@gmail.com"}, true}, // Google hosts it, whatever else it says
		{account.Identity{Email: "a@company.example", Verified: true, HostedDomain: "company.example"}, true},
		{account.Identity{Email: "a@second.example", Verified: true, HostedDomain: "company.example"}, true},

		{account.Identity{Email: "a@company.example", Verified: true}, false}, // hd is missing: checked once, long ago
		{account.Identity{Email: "a@company.example", HostedDomain: "company.example"}, false},
		{account.Identity{Email: "a@company.example"}, false},
		{account.Identity{Email: "a@googlemail.com", Verified: true}, false}, // not in Google's rule
		{account.Identity{Email: "a@notgmail.com", Verified: true}, false},
		{account.Identity{Email: "a@gmail.com.example", Verified: true}, false},
		{account.Identity{Email: "gmail.com", Verified: true}, false},
		{account.Identity{Verified: true}, false},
	} {
		if got := c.who.SpeaksForAddress(); got != c.want {
			t.Errorf("%+v: %v, want %v", c.who, got, c.want)
		}
	}
}

// The identity provider may be taken away only from who has another way in.
func TestOpensWithoutIdp(t *testing.T) {
	who := account.Subject{Issuer: "https://id.test", Sub: "s"}
	for _, c := range []struct {
		a      account.Account
		google bool
		want   bool
	}{
		{account.Account{Idp: who, PasswordHash: "h"}, false, true},
		{account.Account{Idp: who, GoogleSub: "g"}, true, true},
		{account.Account{Idp: who, GoogleSub: "g"}, false, false}, // Google is switched off
		{account.Account{Idp: who}, true, false},
	} {
		if got := c.a.OpensWithoutIdp(c.google); got != c.want {
			t.Errorf("%+v, Google %v: %v", c.a, c.google, got)
		}
	}
}

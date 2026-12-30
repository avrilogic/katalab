package account

import (
	"testing"
	"time"
)

// What becomes of an account whose owner is gone at idp (docu/architecture.md, "Gone at
// idp").
func TestJudgeLeaving(t *testing.T) {
	there := Subject{Issuer: "https://id.example.org", Sub: "ada"}
	kept := Account{Idp: there, KeptBy: there.Issuer}
	linked := Account{Idp: there}
	with := func(a Account, change func(*Account)) Account { change(&a); return a }
	google := func(a *Account) { a.GoogleSub = "g" }
	password := func(a *Account) { a.PasswordHash = "h" }
	held := func(a *Account) { a.HeldAt = time.Unix(1, 0) }
	for says, c := range map[string]struct {
		a    Account
		d    Departures
		want leaving
	}{
		"kept there":                 {kept, Departures{}, leavesKataLab},
		"kept there, Google as well": {with(kept, google), Departures{}, leavesKataLab},
		"no other way in":            {linked, Departures{}, leavesKataLab},
		"a password here":            {with(linked, password), Departures{Gone: 9}, leavesIdp},
		"Google here":                {with(linked, google), Departures{Held: 9}, leavesIdp},
		"the fifth of a day":         {kept, Departures{Gone: 4}, leavesKataLab},
		"the sixth":                  {kept, Departures{Gone: 5}, leavesLater},
		"others wait":                {linked, Departures{Gone: 2, Held: 3}, leavesLater},
		"it waits":                   {with(kept, held), Departures{Held: 1}, waits},
	} {
		if got := judgeLeaving(c.a, c.d); got != c.want {
			t.Errorf("%s: %d, want %d", says, got, c.want)
		}
	}
}

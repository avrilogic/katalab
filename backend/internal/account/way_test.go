package account

import (
	"context"
	"strings"
	"testing"
	"time"

	"katalab/internal/kernel"
)

// What follows from coming back from idp: the one rule, and it never looks at an
// address.
func TestJudge(t *testing.T) {
	mine, stranger := facts{linked: true, mine: true, agreed: true}, facts{linked: true, agreed: true}
	for _, c := range []struct {
		wish Wish
		f    facts
		want step
	}{
		{WishSignIn, facts{linked: true}, stepEnter},
		{WishSignUp, facts{linked: true}, stepEnter},
		{WishSignIn, facts{}, stepAsk},
		{WishSignIn, facts{mayOpen: true}, stepAsk}, // they may have an account here
		{WishSignUp, facts{mayOpen: true}, stepOpen},
		{WishSignUp, facts{}, stepAsk},

		{WishLink, facts{}, stepLink},
		{WishLink, mine, stepNothing},
		{WishLink, stranger, stepTaken},
		{WishLink, facts{other: true}, stepAlready},

		{WishMove, facts{agreed: true}, stepMove},
		{WishMove, mine, stepMove},
		{WishMove, facts{}, stepRefuse}, // signed in there, but nobody said yes
		{WishMove, facts{linked: true, mine: true}, stepRefuse},
		{WishMove, stranger, stepTaken},
		{WishMove, facts{other: true, agreed: true}, stepAlready},

		{WishTakeBack, mine, stepTakeBack},
		{WishTakeBack, facts{linked: true, mine: true}, stepRefuse},
		{WishTakeBack, stranger, stepOther},
		{WishTakeBack, facts{agreed: true}, stepOther},
	} {
		if got := judge(c.wish, c.f); got != c.want {
			t.Errorf("%s with %+v: %d, want %d", c.wish, c.f, got, c.want)
		}
	}
}

func TestJudgeOpening(t *testing.T) {
	for _, c := range []struct {
		email               string
		taken, registration bool
		want                Opening
	}{
		{"a@example.test", false, true, OpeningAllowed},
		{"a@example.test", true, true, OpeningTaken},
		{"a@example.test", true, false, OpeningTaken},
		{"a@example.test", false, false, OpeningClosed},
		{"", false, true, OpeningNoAddress},
	} {
		if got := judgeOpening(c.email, c.taken, c.registration); got != c.want {
			t.Errorf("%+v: %d", c, got)
		}
	}
}

// What a session is told whose owner idp has something to say about.
func TestStanding(t *testing.T) {
	for is, kind := range map[Is]kernel.Kind{Rests: kernel.Unavailable, Over: kernel.Unauthenticated, Closed: kernel.Forbidden} {
		if err := (Standing{Is: is}).refusal("id.test"); !kernel.Is(err, kind) {
			t.Errorf("%d: %v", is, err)
		}
	}
	if err := (Standing{Is: Goes}).refusal("id.test"); err != nil {
		t.Error(err)
	}
}

// While idp is silent nobody manages anything, admins least of all by mistake.
func TestManages(t *testing.T) {
	for _, c := range []struct {
		actor kernel.Actor
		want  kernel.Kind
	}{
		{Caller{Account: Account{Admin: true}}.Actor(), 0},
		{Caller{Account: Account{Admin: true}, Silent: "id.test"}.Actor(), kernel.Unavailable},
		{Caller{Silent: "id.test"}.Actor(), kernel.Forbidden},
		{Caller{}.Actor(), kernel.Forbidden},
	} {
		if err := c.actor.Manages(); c.want == 0 && err != nil || c.want != 0 && !kernel.Is(err, c.want) {
			t.Errorf("%+v: %v", c.actor, err)
		}
	}
}

func TestCalledAs(t *testing.T) {
	a := Account{Email: "old@example.test", Name: "Old"}
	if got := a.CalledAs("New@Example.test", " New "); got.Email != "new@example.test" || got.Name != "New" {
		t.Errorf("%+v", got)
	}
	// What idp does not say, or what does not fit here, stays as it was.
	if got := a.CalledAs("", ""); got != a {
		t.Errorf("%+v", got)
	}
	if got := a.CalledAs("no address", strings.Repeat("x", 200)); got.Email != a.Email || len(got.Name) != maxName {
		t.Errorf("%+v", got)
	}
}

func TestLength(t *testing.T) {
	for s, want := range map[string]time.Duration{
		"24h": 24 * time.Hour, "30m": 30 * time.Minute, "7d": 7 * 24 * time.Hour, "30d": maxLength,
		"31d": 0, "": 0, "h": 0, "0h": 0, "-1h": 0, "24": 0, "1.5h": 0, "99999999999d": 0,
	} {
		if got, err := length(s); got != want || (err == nil) != (want > 0) {
			t.Errorf("%q: %v, %v", s, got, err)
		}
	}
}

// An account that ends is no way in afterwards, and is never connected.
func TestPassing(t *testing.T) {
	now := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	for _, c := range []struct {
		ends    time.Time
		ended   bool
		passing bool
	}{{time.Time{}, false, false}, {now.Add(time.Second), false, true}, {now, true, true}} {
		a := Account{EndsAt: c.ends}
		if a.ended(now) != c.ended || (a.passing() != nil) != c.passing || (a.mayMove() != nil) != c.passing {
			t.Errorf("%+v", c)
		}
	}
	if (Account{KeptBy: "https://id.test"}).mayMove() == nil {
		t.Error("an account moves there once")
	}
}

type oneThere struct {
	Store
	a Account
}

func (o oneThere) ByIdp(_ context.Context, who Subject) (Account, error) {
	if who != o.a.Idp {
		return Account{}, kernel.Fail(kernel.NotFound, "there is no such account")
	}
	return o.a, nil
}

type lineTo struct {
	Line
	issuer string
}

func (l lineTo) There() (There, bool) { return There{Issuer: l.issuer}, l.issuer != "" }

// Whom idp asks for is who is linked with that very idp.
func TestAskedFor(t *testing.T) {
	now, there := time.Unix(1000, 0), "https://id.example.org"
	ada := Account{Admin: true, Idp: Subject{Issuer: there, Sub: "ada"}}
	ended := ada
	ended.EndsAt = now
	for what, c := range map[string]struct {
		a           Account
		issuer, sub string
		no          kernel.Kind
	}{
		"ada":           {ada, there, "ada", 0},
		"a stranger":    {ada, there, "eve", kernel.NotFound},
		"another idp":   {ada, "https://other.example.org", "ada", kernel.NotFound},
		"ended":         {ended, there, "ada", kernel.NotFound},
		"not connected": {ada, "", "ada", kernel.Unavailable},
	} {
		s := &Service{Store: oneThere{a: c.a}, Line: lineTo{issuer: c.issuer}, Now: func() time.Time { return now }}
		who, err := s.AskedFor(t.Context(), c.sub)
		if c.no == 0 && (err != nil || !who.Admin) || c.no != 0 && !kernel.Is(err, c.no) {
			t.Errorf("%s: %+v, %v", what, who, err)
		}
	}
}

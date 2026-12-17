package tutor

import (
	"strings"
	"testing"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

var noon = time.Date(2026, 12, 14, 12, 0, 0, 0, time.UTC)

// sonnet is 2, 0.10 and 10 dollars for a million tokens.
var sonnet = Price{Input: 2 * Dollar, Cached: Dollar / 10, Output: 10 * Dollar}

func TestCost(t *testing.T) {
	for _, c := range []struct {
		used Tokens
		want int64
	}{
		{Tokens{}, 0},
		{Tokens{Input: 1}, 2},
		{Tokens{Cached: 1}, 1}, // rounded up
		{Tokens{Input: 2000, Cached: 4000, Output: 1000}, 4000 + 400 + 10000},
		{Tokens{CacheWrite: 1000}, 2500},
	} {
		if got := sonnet.Cost(c.used); got != c.want {
			t.Errorf("%+v: %d, want %d", c.used, got, c.want)
		}
	}
	// Whatever the tokens are, the amount set aside is enough.
	if most := sonnet.Most(6000, 1000); most < sonnet.Cost(Tokens{CacheWrite: 6000, Output: 1000}) {
		t.Errorf("only %d set aside", most)
	}
}

func TestAllow(t *testing.T) {
	s := Settings{Enabled: true, PerMinute: 5, PerDay: 40, DayBudget: 5 * Dollar, MonthBudget: 80 * Dollar}
	u := Usage{Cost: Dollar, At: noon}
	again, trial := u, u
	again.Again, trial.Again, trial.Trial = true, true, true
	off := s
	off.Enabled = false
	for name, c := range map[string]struct {
		s    Settings
		u    Usage
		b    Spent
		want kernel.Kind
		text string
	}{
		"free":                        {s, u, Spent{Minute: 4, Day: 39, Today: 4 * Dollar, Month: 79 * Dollar}, 0, ""},
		"off":                         {off, u, Spent{}, kernel.Precondition, "switched off"},
		"off, but a trial":            {off, trial, Spent{Minute: 99, Day: 99, Blocked: true}, 0, ""},
		"blocked":                     {s, u, Spent{Blocked: true}, kernel.Forbidden, ""},
		"minute":                      {s, u, Spent{Minute: 5}, kernel.Exhausted, "5 questions a minute"},
		"day":                         {s, u, Spent{Day: 40}, kernel.Exhausted, "40 questions a day; it goes on in about 12 hours"},
		"a second model is no second": {s, again, Spent{Minute: 5, Day: 40}, 0, ""},
		"budget of the day":           {s, u, Spent{Today: 4*Dollar + 1}, kernel.Exhausted, "today"},
		"budget of the month":         {s, u, Spent{Month: 79*Dollar + 1}, kernel.Exhausted, "month"},
		"a trial costs as well":       {s, trial, Spent{Today: 5 * Dollar}, kernel.Exhausted, "today"},
	} {
		err := c.s.Allow(c.u, c.b)
		if c.want == 0 && err != nil || c.want != 0 && (!kernel.Is(err, c.want) || !strings.Contains(err.Error(), c.text)) {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestWarn(t *testing.T) {
	s := Settings{MonthBudget: 10 * Dollar}
	if s.Warn(8*Dollar-1, noon) || !s.Warn(8*Dollar, noon) {
		t.Error("the limit is 80 %")
	}
	if s.Warned = "2026-12"; s.Warn(10*Dollar, noon) || !s.Warn(10*Dollar, noon.AddDate(0, 1, 0)) {
		t.Error("once a month")
	}
}

func TestOffers(t *testing.T) {
	p, m := Provider{ID: uuid.NewV7(), Enabled: true}, Model{ID: uuid.NewV7(), Enabled: true}
	m.ProviderID = p.ID
	mine := Function{ID: "mine", Name: "Mine", Place: AtExercise, Model: m.ID, Enabled: true, AdminsOnly: true}
	s := Set{Settings: Settings{Enabled: true}, Providers: []Provider{p}, Models: []Model{m}, Functions: []Function{mine}}
	if n := len(s.AllFunctions()); n != len(BuiltIn())+1 {
		t.Errorf("%d functions", n)
	}
	count := func(s Set, admin bool) int { return len(s.Offers(kernel.Actor{Admin: admin})) }
	// The others have no model yet.
	if count(s, false) != 0 || count(s, true) != 1 {
		t.Error(count(s, false), count(s, true))
	}
	off := s
	off.Providers = []Provider{{ID: p.ID}}
	if count(off, true) != 0 {
		t.Error("the provider is off")
	}
	if off = s; true {
		off.Settings.Enabled = false
	}
	if count(off, true) != 0 {
		t.Error("the tutor is off")
	}
}

func TestProviderAddress(t *testing.T) {
	allowed := []string{"https://api.anthropic.com"}
	p := Provider{Name: " Claude ", Kind: Anthropic, URL: "https://api.anthropic.com/"}
	if err := p.Check(allowed); err != nil || p.Name != "Claude" || p.URL != allowed[0] {
		t.Error(p, err)
	}
	for _, u := range []string{"", "http://192.168.1.1", "https://api.anthropic.com.evil.example", "https://api.anthropic.com/../x"} {
		p.URL = u
		if err := p.Check(allowed); !kernel.Is(err, kernel.Invalid) {
			t.Errorf("%q was taken", u)
		}
	}
}

func TestInstructionsAreKept(t *testing.T) {
	before := Function{Name: "F", Place: AtError, MaxOutput: 1000, Instructions: "one"}
	for _, next := range []string{"two", "two", "three", "one"} {
		f := Function{Name: "F", Place: AtError, MaxOutput: 1000, Instructions: next}
		if err := f.Change(before, Set{}); err != nil {
			t.Fatal(err)
		}
		before = f
	}
	if got := strings.Join(before.Former, " "); got != "three two" {
		t.Error(got)
	}
	f := before
	if f.Model = uuid.NewV7(); f.Change(before, Set{}) == nil {
		t.Error("an unknown model was taken")
	}
}

func TestPrompt(t *testing.T) {
	ask := Function{Name: "Ask", Place: AtQuestion}
	q := Question{Text: " why? ", Source: "a\nb", Verdict: "Does not compile", Output: "E" + strings.Repeat("x", 2*maxRunOutput) + "Z", First: 2, Last: 9}
	if err := q.check(ask); err != nil {
		t.Fatal(err)
	}
	long := strings.Repeat("l", maxHistory-10)
	before := []Message{{Text: "old"}, {Text: long, Answer: true}, {Text: "unanswered"}}
	got := turns(before, ask, q, nil)
	// The oldest did not fit, an answer without its question is left out, and
	// two questions in a row are one.
	if len(got) != 1 || got[0].Answer || !strings.HasPrefix(got[0].Text, "unanswered\n\n<code_now>\n1| a\n2| b\n</code_now>\n") {
		t.Errorf("%+v", got)
	}
	last := got[0].Text
	if !strings.Contains(last, "<learner>\nwhy?\n</learner>") || strings.Contains(last, "selected_lines") || len(last) > maxRunOutput+500 {
		t.Error(last)
	}
	if !strings.Contains(last, "Does not compile\nEx") || !strings.Contains(last, "xZ\n</last_run>") {
		t.Error("beginning and end of the output are missing")
	}

	for name, bad := range map[string]Question{
		"nothing asked": {Source: "a"}, "too long": {Text: strings.Repeat("ä", maxQuestion+1)},
		"code too long": {Text: "x", Source: strings.Repeat("a", MaxSource+1)}, "no text": {Text: "x", Source: "\x00"},
	} {
		if err := bad.check(ask); !kernel.Is(err, kernel.Invalid) {
			t.Errorf("%s: %v", name, err)
		}
	}
	// The prompt says what the model must not have, so nobody adds it here.
	if s := system(Function{Instructions: "INSTRUCTION"}, Exercise{Name: "if1", Source: "SOURCE"}, nil); !strings.Contains(s, "INSTRUCTION") || !strings.Contains(s, "SOURCE") || strings.Contains(s, "<hint>") {
		t.Error(s)
	}
}

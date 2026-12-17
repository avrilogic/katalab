package tutor

import (
	"fmt"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Dollar in the unit of every amount here: millionths of a US dollar.
const Dollar int64 = 1_000_000

// Price for a million tokens.
type Price struct{ Input, Cached, Output int64 }

// Tokens of one answer. Input are those that were neither read from a cache
// nor written into one.
type Tokens struct{ Input, CacheWrite, Cached, Output int64 }

// Cost of an answer, rounded up. Writing into the cache costs a quarter more
// than fresh input, at the one provider that charges for it.
func (p Price) Cost(t Tokens) int64 {
	quarters := (t.Input*4+t.CacheWrite*5)*p.Input + 4*t.Cached*p.Cached + 4*t.Output*p.Output
	return (quarters + 4*Dollar - 1) / (4 * Dollar)
}

// Most is the highest possible cost of an answer: no token is shorter than a
// byte, and providers add a little of their own.
func (p Price) Most(promptBytes, maxOutput int) int64 {
	return p.Cost(Tokens{CacheWrite: int64(promptBytes) + 1000, Output: int64(maxOutput)})
}

// Settings of everything.
type Settings struct {
	Enabled                          bool
	PerMinute, PerDay, PerAddressDay int
	DayBudget, MonthBudget           int64
	// ReviewWeight is how many questions a review of a design counts as
	// (FR-009 of spec 010).
	ReviewWeight int
	// Warned is the month in which the admins were told.
	Warned string
}

// Check refuses settings that cannot be meant.
func (s Settings) Check() error {
	for _, n := range []int{s.PerMinute, s.PerDay, s.PerAddressDay} {
		if n < 1 || n > 100_000 {
			return kernel.Fail(kernel.Invalid, "a limit is between 1 and 100,000; to let nobody ask, switch the tutor off")
		}
	}
	if s.ReviewWeight < 1 || s.ReviewWeight > 10 {
		return kernel.Fail(kernel.Invalid, "a review counts as 1 to 10 questions")
	}
	for _, b := range []int64{s.DayBudget, s.MonthBudget} {
		if b < 0 || b > 100_000*Dollar {
			return kernel.Fail(kernel.Invalid, "a budget is between 0 and 100,000 dollars")
		}
	}
	return nil
}

// Usage is one answer in the books.
type Usage struct {
	ID              uuid.UUID
	Function, Model string
	Cost            int64
	// Again marks the second model of the same question.
	Again bool
	// Trial is a question of an admin, which no limit but the budget stops.
	Trial bool
	// Weight is how many questions it counts as; 0 is 1.
	Weight int
	At     time.Time
}

// Spent is what the books say before an answer.
type Spent struct {
	// Minute and Day count the questions of the person.
	Minute, Day int
	// Today and Month are the cost of everybody.
	Today, Month int64
	Blocked      bool
}

// Days and months are those of UTC, the same for everybody.
func startOfDay(t time.Time) time.Time {
	y, m, d := t.UTC().Date()
	return time.Date(y, m, d, 0, 0, 0, 0, time.UTC)
}

func startOfMonth(t time.Time) time.Time {
	y, m, _ := t.UTC().Date()
	return time.Date(y, m, 1, 0, 0, 0, 0, time.UTC)
}

func monthName(t time.Time) string { return t.UTC().Format("2006-01") }

// Since tells a store from when on to count.
type Since struct{ Minute, Day, Month time.Time }

func since(now time.Time) Since {
	return Since{now.Add(-time.Minute), startOfDay(now), startOfMonth(now)}
}

// Allow decides whether an answer may start.
func (s Settings) Allow(u Usage, b Spent) error {
	switch {
	case !s.Enabled && !u.Trial:
		return kernel.Fail(kernel.Precondition, "the tutor is switched off")
	case b.Blocked && !u.Trial:
		return kernel.Fail(kernel.Forbidden, "this account cannot ask the tutor any more; write to the operator if you think that is wrong")
	case !u.Again && b.Minute+u.weight() > s.PerMinute:
		return kernel.Fail(kernel.Exhausted, "the limit is %d questions a minute%s; please wait a moment", s.PerMinute, u.counts())
	case !u.Again && b.Day+u.weight() > s.PerDay:
		return kernel.Fail(kernel.Exhausted, "the limit is %d questions a day%s; it goes on in %s", s.PerDay, u.counts(), untilTomorrow(u.At))
	case b.Month+u.Cost > s.MonthBudget:
		return kernel.Fail(kernel.Exhausted, "the tutor has used up its budget for this month; it is back on the 1st")
	case b.Today+u.Cost > s.DayBudget:
		return kernel.Fail(kernel.Exhausted, "the tutor has used up its budget for today; it goes on in %s", untilTomorrow(u.At))
	}
	return nil
}

func (u Usage) weight() int { return max(1, u.Weight) }

// counts says in a refusal that this answer counts as more than one.
func (u Usage) counts() string {
	if u.weight() == 1 {
		return ""
	}
	return fmt.Sprintf(", and a review counts as %d", u.weight())
}

func untilTomorrow(now time.Time) string {
	left := startOfDay(now).AddDate(0, 0, 1).Sub(now)
	switch h := int(left.Round(time.Hour).Hours()); h {
	case 0:
		return "less than an hour"
	case 1:
		return "about an hour"
	default:
		return fmt.Sprintf("about %d hours", h)
	}
}

// Warn reports whether the admins have to be told now that 80 % of the
// month's budget is gone.
func (s Settings) Warn(month int64, now time.Time) bool {
	return s.MonthBudget > 0 && month*5 >= s.MonthBudget*4 && s.Warned != monthName(now)
}

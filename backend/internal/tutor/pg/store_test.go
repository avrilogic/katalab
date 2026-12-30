package pg_test

import (
	"context"
	"errors"
	"sync"
	"sync/atomic"
	"testing"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/account"
	accountpg "katalab/internal/account/pg"
	"katalab/internal/kernel"
	"katalab/internal/platform/testdb"
	"katalab/internal/tutor"
	"katalab/internal/tutor/pg"
)

var noon = time.Date(2026, 12, 14, 12, 0, 0, 0, time.UTC)

func person(t *testing.T, db *pgxpool.Pool, email string) kernel.Actor {
	t.Helper()
	id := uuid.NewV7()
	if err := accountpg.NewStore(db).Insert(t.Context(), account.Account{ID: id, Email: email, Name: "x", PasswordHash: "x", CreatedAt: noon}); err != nil {
		t.Fatal(err)
	}
	return kernel.Actor{ID: id}
}

func must(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestConversationsArePrivate(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	me, other := person(t, db, "a@example.test"), person(t, db, "b@example.test")
	q := tutor.Message{ID: uuid.NewV7(), ExerciseID: "rustlings/if1", Text: "why?", CreatedAt: noon}
	a := tutor.Message{ID: uuid.NewV7(), ExerciseID: "rustlings/if1", Text: "because", Answer: true, Incomplete: true, CreatedAt: noon}
	must(t, s.AddMessage(ctx, me, q))
	must(t, s.AddMessage(ctx, me, a))

	got, err := s.Messages(ctx, me, "rustlings/if1")
	if err != nil || len(got) != 2 || got[0].Text != "why?" || !got[1].Answer || !got[1].Incomplete {
		t.Errorf("%+v %v", got, err)
	}
	if got, err := s.Messages(ctx, other, "rustlings/if1"); err != nil || len(got) != 0 {
		t.Errorf("%+v %v", got, err)
	}
	if err := s.Report(ctx, other, a.ID); !kernel.Is(err, kernel.NotFound) {
		t.Error("somebody else's answer was reported", err)
	}
	if err := s.Report(ctx, me, q.ID); !kernel.Is(err, kernel.NotFound) {
		t.Error("a question is no answer", err)
	}
	must(t, s.Report(ctx, me, a.ID))
	b, err := s.Books(ctx, noon, tutor.Since{Day: noon, Month: noon})
	if err != nil || len(b.Reports) != 1 || b.Reports[0].Question != "why?" || b.Reports[0].Text != "because" {
		t.Errorf("%+v %v", b.Reports, err)
	}
	must(t, s.Dismiss(ctx, a.ID))
	must(t, s.Clear(ctx, other, ""))
	if got, _ := s.Messages(ctx, me, "rustlings/if1"); len(got) != 2 || got[1].Reported {
		t.Errorf("%+v", got)
	}
	must(t, s.Clear(ctx, me, ""))
	if got, _ := s.Messages(ctx, me, "rustlings/if1"); len(got) != 0 {
		t.Errorf("%+v", got)
	}
}

func TestAgreements(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	me, other := person(t, db, "a@example.test"), person(t, db, "b@example.test")
	p := tutor.Provider{ID: uuid.NewV7(), Name: "P", Kind: tutor.OpenAI, URL: "http://a", Enabled: true}
	must(t, s.SaveProvider(ctx, p, false))
	must(t, s.Agree(ctx, me, []uuid.UUID{p.ID, uuid.NewV7()}, noon))
	must(t, s.Agree(ctx, me, []uuid.UUID{p.ID}, noon))
	count := func(a kernel.Actor) int {
		list, err := s.Agreed(ctx, a)
		must(t, err)
		return len(list)
	}
	if count(me) != 1 || count(other) != 0 {
		t.Error(count(me), count(other))
	}
	must(t, s.SaveProvider(ctx, p, false))
	if count(me) != 1 {
		t.Error("a new name is no new provider")
	}
	must(t, s.SaveProvider(ctx, p, true))
	if count(me) != 0 {
		t.Error("another address needs a new agreement")
	}
}

func TestWhatIsInUseStays(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	p := tutor.Provider{ID: uuid.NewV7(), Name: "P", Kind: tutor.Anthropic, URL: "http://a", SealedKey: []byte{1}, Enabled: true}
	m := tutor.Model{ID: uuid.NewV7(), ProviderID: p.ID, Name: "m", Price: tutor.Price{Input: 1, Cached: 2, Output: 3}, Effort: "low", Enabled: true}
	f := tutor.Function{ID: "question", Name: "Ask", Place: tutor.AtQuestion, Instructions: "i", Former: []string{"h"}, Model: m.ID, MaxOutput: 100, Enabled: true}
	must(t, s.SaveProvider(ctx, p, false))
	must(t, s.SaveModel(ctx, m))
	must(t, s.SaveFunction(ctx, f))
	set, err := s.Set(ctx)
	if err != nil || set.Settings.Enabled || len(set.Providers) != 1 || set.Models[0] != m || set.Functions[0].Model != m.ID || set.Functions[0].Former[0] != "h" || set.Functions[0].Second != uuid.Nil() {
		t.Errorf("%+v %v", set, err)
	}
	if err := s.DeleteProvider(ctx, p.ID); !kernel.Is(err, kernel.Precondition) {
		t.Error(err)
	}
	if err := s.DeleteModel(ctx, m.ID); !kernel.Is(err, kernel.Precondition) {
		t.Error(err)
	}
	must(t, s.DeleteFunction(ctx, f.ID))
	must(t, s.DeleteModel(ctx, m.ID))
	must(t, s.DeleteProvider(ctx, p.ID))
}

// Many questions at once never take more than the budget.
func TestBudgetHolds(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	must(t, s.SaveSettings(ctx, tutor.Settings{Enabled: true, PerMinute: 100, PerDay: 100, PerAddressDay: 1, DayBudget: 1000, MonthBudget: 5000, ReviewWeight: 3}))
	me, other := person(t, db, "a@example.test"), person(t, db, "b@example.test")
	from := tutor.Since{Minute: noon.Add(-time.Minute), Day: noon.Add(-12 * time.Hour), Month: noon.AddDate(0, 0, -13)}
	var through atomic.Int32
	var wg sync.WaitGroup
	for i := range 40 {
		who := []kernel.Actor{me, other}[i%2]
		wg.Go(func() {
			u := tutor.Usage{ID: uuid.NewV7(), Function: "f", Model: "m", Cost: 150, At: noon}
			err := s.Reserve(ctx, who, u, from, func(set tutor.Settings, b tutor.Spent) error { return set.Allow(u, b) })
			if err == nil {
				through.Add(1)
			} else if !kernel.Is(err, kernel.Exhausted) {
				t.Error(err)
			}
		})
	}
	wg.Wait()
	if through.Load() != 6 {
		t.Errorf("%d answers for 150 each went through with a budget of 1000", through.Load())
	}

	// The real cost takes the place of the highest one.
	u := tutor.Usage{ID: uuid.NewV7(), Function: "f", Model: "m", Cost: 100, At: noon}
	look := func(want tutor.Spent) func(tutor.Settings, tutor.Spent) error {
		return func(_ tutor.Settings, b tutor.Spent) error {
			if b.Today != want.Today || b.Blocked != want.Blocked {
				t.Errorf("%+v", b)
			}
			return nil
		}
	}
	must(t, s.Block(ctx, me.ID, true))
	must(t, s.Reserve(ctx, me, u, from, look(tutor.Spent{Today: 900, Blocked: true})))
	if sum, err := s.Settle(ctx, u.ID, 7, from.Month); err != nil || sum != 907 {
		t.Error(sum, err)
	}
	// Who was refused has no entry.
	u.ID = uuid.NewV7()
	no := errors.New("no")
	if err := s.Reserve(ctx, me, u, from, func(tutor.Settings, tutor.Spent) error { return no }); !errors.Is(err, no) {
		t.Error(err)
	}

	// With the account goes the person, not the number.
	_, err := accountpg.NewStore(db).Delete(context.WithoutCancel(ctx), account.Account{ID: me.ID, Email: "a@example.test"}, time.Time{})
	must(t, err)
	b, err := s.Books(ctx, from.Day, from)
	if err != nil || b.Today != 907 || len(b.Days) != 1 || b.Days[0].Name != "2026-12-14" || b.Days[0].Answers != 7 || len(b.Accounts) != 1 {
		t.Errorf("%+v %v", b, err)
	}
}

func TestForget(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	me := person(t, db, "a@example.test")
	add := func(exercise string, at time.Time) {
		must(t, s.AddMessage(ctx, me, tutor.Message{ID: uuid.NewV7(), ExerciseID: exercise, Text: "x", CreatedAt: at}))
	}
	old := noon.Add(-tutor.Keep - time.Hour)
	add("gone", old)
	add("alive", old)
	add("alive", noon)
	free := func(tutor.Settings, tutor.Spent) error { return nil }
	must(t, s.Reserve(ctx, me, tutor.Usage{ID: uuid.NewV7(), Cost: 5, At: old}, tutor.Since{}, free))
	must(t, s.Forget(ctx, noon.Add(-tutor.Keep)))
	for exercise, want := range map[string]int{"gone": 0, "alive": 2} {
		if got, err := s.Messages(ctx, me, exercise); err != nil || len(got) != want {
			t.Errorf("%s: %d %v", exercise, len(got), err)
		}
	}
	b, err := s.Books(ctx, old, tutor.Since{Day: old, Month: old})
	if err != nil || b.Month != 5 || len(b.Accounts) != 0 {
		t.Errorf("%+v %v", b, err)
	}
}

// A review counts as several questions (spec 010, FR-009), for whom it was.
func TestWeight(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	must(t, s.SaveSettings(ctx, tutor.Settings{Enabled: true, PerMinute: 100, PerDay: 100, PerAddressDay: 1, DayBudget: 1000, MonthBudget: 5000, ReviewWeight: 4}))
	if set, err := s.Set(ctx); err != nil || set.Settings.ReviewWeight != 4 {
		t.Fatalf("%+v %v", set.Settings, err)
	}
	me, other := person(t, db, "a@example.test"), person(t, db, "b@example.test")
	from := tutor.Since{Minute: noon.Add(-time.Minute), Day: noon.Add(-12 * time.Hour), Month: noon.AddDate(0, 0, -13)}
	free := func(tutor.Settings, tutor.Spent) error { return nil }
	must(t, s.Reserve(ctx, me, tutor.Usage{ID: uuid.NewV7(), Function: "f", Model: "m", Cost: 1, At: noon, Weight: 3}, from, free))
	must(t, s.Reserve(ctx, me, tutor.Usage{ID: uuid.NewV7(), Function: "f", Model: "m", Cost: 1, At: noon}, from, free))
	if b, err := s.Spent(ctx, me, from); err != nil || b.Day != 4 || b.Minute != 4 || b.Today != 2 {
		t.Errorf("mine: %+v %v", b, err)
	}
	if b, err := s.Spent(ctx, other, from); err != nil || b.Day != 0 || b.Today != 2 {
		t.Errorf("another's: %+v %v", b, err)
	}
}

package pg_test

import (
	"slices"
	"testing"
	"time"
	"uuid"

	"katalab/internal/account"
	accountpg "katalab/internal/account/pg"
	"katalab/internal/kernel"
	"katalab/internal/platform/testdb"
	"katalab/internal/practice"
	"katalab/internal/practice/pg"
)

var noon = time.Date(2026, 12, 17, 12, 0, 0, 0, time.UTC)

func TestStore(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	people := accountpg.NewStore(db)
	person := func(email string) (kernel.Actor, account.Account) {
		a := account.Account{ID: uuid.NewV7(), Email: email, Name: "x", PasswordHash: "x", CreatedAt: noon}
		if err := people.Insert(ctx, a); err != nil {
			t.Fatal(err)
		}
		return kernel.Actor{ID: a.ID}, a
	}
	me, myAccount := person("a@example.test")
	other, _ := person("b@example.test")

	mine := []practice.Action{
		{At: noon, Exercise: "rustlings/if1", Kind: practice.RunFailed},
		{At: noon.Add(time.Second), Exercise: "rustlings/if1", Kind: practice.RunPassed},
		{At: noon.Add(2 * time.Second), Kind: practice.Reset, Concept: "control-flow"},
	}
	for _, a := range slices.Backward(mine) {
		if err := s.Record(ctx, me, a); err != nil {
			t.Fatal(err)
		}
	}
	if err := s.Record(ctx, other, practice.Action{At: noon, Exercise: "clings/x", Kind: practice.Hint}); err != nil {
		t.Fatal(err)
	}
	got, err := s.Actions(ctx, me)
	if err != nil || !slices.EqualFunc(got, mine, func(a, b practice.Action) bool {
		return a.At.Equal(b.At) && a.Exercise == b.Exercise && a.Kind == b.Kind && a.Concept == b.Concept
	}) {
		t.Errorf("%+v %v", got, err)
	}

	// Nobody sees another account's actions, and guests have none.
	if theirs, err := s.Actions(ctx, other); err != nil || len(theirs) != 1 || theirs[0].Exercise != "clings/x" {
		t.Errorf("%+v %v", theirs, err)
	}
	guest := kernel.Actor{ID: me.ID, Guest: true}
	if list, err := s.Actions(ctx, guest); err != nil || len(list) != 0 {
		t.Errorf("guest: %+v %v", list, err)
	}
	if err := s.Record(ctx, guest, mine[0]); err == nil {
		t.Error("a guest left an action")
	}

	// Deleting the account deletes its actions.
	if _, err := people.Delete(ctx, myAccount, time.Time{}); err != nil {
		t.Fatal(err)
	}
	if list, err := s.Actions(ctx, me); err != nil || len(list) != 0 {
		t.Errorf("after deleting: %+v %v", list, err)
	}
}

func TestProfilesAndDays(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	people := accountpg.NewStore(db)
	person := func(email string) kernel.Actor {
		a := account.Account{ID: uuid.NewV7(), Email: email, Name: "x", PasswordHash: "x", CreatedAt: noon}
		if err := people.Insert(ctx, a); err != nil {
			t.Fatal(err)
		}
		return kernel.Actor{ID: a.ID}
	}
	me, other := person("c@example.test"), person("d@example.test")

	p, err := s.Profile(ctx, me)
	if err != nil || p.Saved() || p.Minutes != 20 {
		t.Fatalf("%+v %v", p, err)
	}
	p.Importance, p.Minutes, p.Language = map[string]int{"memory": 4}, 40, practice.C
	if v, err := s.SaveProfile(ctx, me, p); err != nil || v != 1 {
		t.Fatalf("%d %v", v, err)
	}
	if _, err := s.SaveProfile(ctx, me, p); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("saved twice from version 0: %v", err)
	}
	got, err := s.Profile(ctx, me)
	if err != nil || got.Version != 1 || got.Importance["memory"] != 4 || got.Minutes != 40 || got.Language != practice.C {
		t.Errorf("%+v %v", got, err)
	}
	if theirs, err := s.Profile(ctx, other); err != nil || theirs.Saved() {
		t.Errorf("another account sees %+v %v", theirs, err)
	}

	if d, err := s.Day(ctx, me, "2026-12-17"); err != nil || d != nil {
		t.Fatalf("%+v %v", d, err)
	}
	entries := []practice.Entry{{Kind: practice.ExerciseEntry, Target: "rustlings/if1", Why: practice.Path, Reason: "r", Concepts: []string{"control-flow"}, Minutes: 4, State: practice.Open}}
	d, err := s.SaveDay(ctx, me, practice.NewDay("2026-12-17", entries, 1, noon))
	if err != nil || d.Data().Version != 1 {
		t.Fatalf("%+v %v", d, err)
	}
	if _, err := s.SaveDay(ctx, me, practice.NewDay("2026-12-17", entries, 1, noon)); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("a second first list: %v", err)
	}
	again, err := s.Day(ctx, me, "2026-12-17")
	if err != nil || again == nil || !slices.EqualFunc(again.Data().Entries, entries, func(a, b practice.Entry) bool {
		return a.Target == b.Target && a.Why == b.Why && a.State == b.State && a.Minutes == b.Minutes && slices.Equal(a.Concepts, b.Concepts)
	}) || again.Data().ProfileVersion != 1 {
		t.Errorf("%+v %v", again, err)
	}
	if theirs, err := s.Day(ctx, other, "2026-12-17"); err != nil || theirs != nil {
		t.Errorf("another account sees %+v %v", theirs, err)
	}

	if days, err := s.Days(ctx, me); err != nil || len(days) != 1 || days[0].Day != "2026-12-17" || len(days[0].Entries) != 1 {
		t.Errorf("days: %+v %v", days, err)
	}
	if days, err := s.Days(ctx, other); err != nil || len(days) != 0 {
		t.Errorf("another account's days: %+v %v", days, err)
	}
	if list, err := s.Intervals(ctx); err != nil || !slices.Equal(list, practice.DefaultIntervals) {
		t.Errorf("intervals: %v %v", list, err)
	}
	if err := s.SaveIntervals(ctx, []int{2, 5}); err != nil {
		t.Fatal(err)
	}
	if list, _ := s.Intervals(ctx); !slices.Equal(list, []int{2, 5}) {
		t.Errorf("saved intervals: %v", list)
	}
}

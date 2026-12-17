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
	if err := people.Delete(ctx, myAccount); err != nil {
		t.Fatal(err)
	}
	if list, err := s.Actions(ctx, me); err != nil || len(list) != 0 {
		t.Errorf("after deleting: %+v %v", list, err)
	}
}

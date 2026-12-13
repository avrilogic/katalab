package pg_test

import (
	"sync"
	"sync/atomic"
	"testing"
	"time"
	"uuid"

	"katalab/internal/account"
	accountpg "katalab/internal/account/pg"
	"katalab/internal/course"
	"katalab/internal/course/pg"
	"katalab/internal/kernel"
	"katalab/internal/platform/testdb"
)

var (
	noon = time.Date(2026, 12, 13, 12, 0, 0, 0, time.UTC)
	ex   = course.Exercise{ID: "rustlings/if1", Source: "original"}
)

func TestStore(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	person := func(email string) kernel.Actor {
		id := uuid.NewV7()
		err := accountpg.NewStore(db).Insert(ctx, account.Account{ID: id, Email: email, Name: "x", PasswordHash: "x", CreatedAt: noon})
		if err != nil {
			t.Fatal(err)
		}
		return kernel.Actor{ID: id}
	}
	me, other := person("a@example.test"), person("b@example.test")

	w, err := s.Get(ctx, me, ex)
	if err != nil || w.State() != course.Untouched {
		t.Fatal(w, err)
	}
	if err := w.Write("mine", 0, noon); err != nil {
		t.Fatal(err)
	}
	if w, err = s.Save(ctx, me, w); err != nil {
		t.Fatal(err)
	}
	w.Solve(noon)
	if w, err = s.Save(ctx, me, w); err != nil {
		t.Fatal(err)
	}
	got, err := s.Get(ctx, me, ex)
	want := course.Data{ExerciseID: ex.ID, Source: "mine", Version: 1, ChangedAt: noon, SolvedAt: noon}
	if d := got.Data(); err != nil || d.Version != want.Version || d.Source != want.Source || !d.ChangedAt.Equal(noon) || !d.SolvedAt.Equal(noon) || w.Data().Version != 1 {
		t.Errorf("%+v %v", got.Data(), err)
	}

	// Nobody else sees or changes it.
	theirs, err := s.Get(ctx, other, ex)
	if err != nil || theirs.State() != course.Untouched {
		t.Errorf("%+v %v", theirs.Data(), err)
	}
	if list, err := s.List(ctx, other); err != nil || len(list) != 0 {
		t.Errorf("%v %v", list, err)
	}
	if err := theirs.Write("theirs", 0, noon); err != nil {
		t.Fatal(err)
	}
	if _, err := s.Save(ctx, other, theirs); err != nil {
		t.Fatal(err)
	}
	if list, err := s.List(ctx, me); err != nil || len(list) != 1 || list[ex.ID].Source != "mine" {
		t.Errorf("%v %v", list, err)
	}

	// A save that was read before the success does not undo it.
	late := course.Restore(ex, course.Data{ExerciseID: ex.ID, Source: "mine", Version: 1})
	if err := late.Write("late", 1, noon); err != nil {
		t.Fatal(err)
	}
	if _, err := s.Save(ctx, me, late); err != nil {
		t.Fatal(err)
	}
	if got, err := s.Get(ctx, me, ex); err != nil || got.State() != course.Solved || got.Data().Source != "late" {
		t.Errorf("%+v %v", got.Data(), err)
	}
}

// Of many saves from the same version one gets through, also of first ones.
func TestSavesAtTheSameTime(t *testing.T) {
	db := testdb.New(t)
	s, ctx := pg.NewStore(db), t.Context()
	me := kernel.Actor{ID: uuid.NewV7()}
	if err := accountpg.NewStore(db).Insert(ctx, account.Account{ID: me.ID, Email: "a@example.test", Name: "x", PasswordHash: "x", CreatedAt: noon}); err != nil {
		t.Fatal(err)
	}
	for version := range int64(2) {
		var wg sync.WaitGroup
		var through atomic.Int32
		for range 8 {
			wg.Go(func() {
				w := course.Restore(ex, course.Data{ExerciseID: ex.ID, Version: version})
				if err := w.Write("x", version, noon); err != nil {
					t.Error(err)
				}
				if _, err := s.Save(ctx, me, w); err == nil {
					through.Add(1)
				} else if !kernel.Is(err, kernel.Conflict) {
					t.Error(err)
				}
			})
		}
		wg.Wait()
		if through.Load() != 1 {
			t.Errorf("version %d: %d saves got through", version, through.Load())
		}
	}
}

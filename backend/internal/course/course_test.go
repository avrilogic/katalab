package course

import (
	"context"
	"maps"
	"strings"
	"testing"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

var noon = time.Date(2026, 12, 13, 12, 0, 0, 0, time.UTC)

func ex(id string) Exercise { return Exercise{ID: id, Source: "original " + id, Solution: "solution"} }

func TestWork(t *testing.T) {
	e := ex("a/1")
	w := NewWork(e)
	if w.State() != Untouched || w.Data().Source != e.Source {
		t.Fatalf("new: %+v", w.Data())
	}
	if err := w.Write("mine", 1, noon); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("wrong version: %v", err)
	}
	if err := w.Write("mine", 0, noon); err != nil || w.Saved().State() != Started {
		t.Errorf("%v, %s", err, w.Saved().State())
	}
	if _, err := w.Solution(e); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("solution too early: %v", err)
	}
	w = w.Saved()
	if !w.Solve(noon) || w.State() != Solved || w.Data().Source != "mine" {
		t.Errorf("solved: %+v", w.Data())
	}
	if w.Solve(noon.Add(time.Hour)) || !w.Data().SolvedAt.Equal(noon) {
		t.Error("the first time counts")
	}
	if s, err := w.Solution(e); err != nil || s != "solution" {
		t.Errorf("%q %v", s, err)
	}
	// Starting over is writing the original; solved stays solved.
	if err := w.Write(e.Source, 1, noon); err != nil || w.State() != Solved {
		t.Errorf("%v, %s", err, w.State())
	}

	back := Restore(e, Data{Source: e.Source, Version: 3})
	if back.State() != Untouched {
		t.Errorf("back to the original: %s", back.State())
	}
	for name, bad := range map[string]string{"large": strings.Repeat("x", MaxSource+1), "binary": "\xff", "nul": "\x00"} {
		if err := back.Write(bad, 3, noon); !kernel.Is(err, kernel.Invalid) {
			t.Errorf("%s: %v", name, err)
		}
	}
	if err := back.Write("", 3, noon); err != nil {
		t.Errorf("an empty text may be saved, only not run: %v", err)
	}
}

func TestSolveWithoutSaving(t *testing.T) {
	w := NewWork(ex("a/1"))
	if !w.Solve(noon) || w.Saved().Data().Version != 0 || w.Data().ChangedAt != noon {
		t.Errorf("%+v", w.Data())
	}
}

func TestProceed(t *testing.T) {
	list := []Exercise{ex("1"), ex("2"), ex("3")}
	for _, c := range []struct {
		solved string
		last   int
		want   string
	}{
		{"", -1, "1"}, {"", 1, "2"}, {"2", 1, "3"}, {"3", 2, "1"}, {"1 3", 2, "2"}, {"1 2 3", 0, ""},
	} {
		states := map[string]State{}
		for id := range strings.FieldsSeq(c.solved) {
			states[id] = Solved
		}
		if got := proceed(list, states, c.last); got != c.want {
			t.Errorf("solved %q, last %d: %q, want %q", c.solved, c.last, got, c.want)
		}
	}
}

// shelf is a catalogue and a store whose writes can be overtaken.
type shelf struct {
	works    map[string]Data
	overtake int
}

func (s *shelf) Courses() []Course {
	return []Course{
		{ID: "a", Lessons: []Lesson{{Exercises: []Exercise{ex("a/1"), ex("a/2")}}}},
		{ID: "b", Lessons: []Lesson{{Exercises: []Exercise{ex("b/1")}}}},
	}
}
func (s *shelf) Exercise(id string) (Exercise, bool) { return ex(id), id != "none" }
func (s *shelf) Concepts() ([]Area, []Concept)       { return nil, nil }
func (s *shelf) Explainers() []Explainer             { return nil }
func (s *shelf) List(context.Context, kernel.Actor) (map[string]Data, error) {
	return maps.Clone(s.works), nil
}
func (s *shelf) Get(_ context.Context, _ kernel.Actor, e Exercise) (*Work, error) {
	if d, ok := s.works[e.ID]; ok {
		return Restore(e, d), nil
	}
	return NewWork(e), nil
}
func (s *shelf) Save(_ context.Context, _ kernel.Actor, w *Work) (*Work, error) {
	id := w.Data().ExerciseID
	if s.overtake > 0 {
		s.overtake--
		d := s.works[id]
		d.Source, d.Version = "typed meanwhile", d.Version+1
		s.works[id] = d
	}
	if s.works[id].Version != w.Data().Version {
		return nil, kernel.Fail(kernel.Conflict, "newer")
	}
	w = w.Saved()
	s.works[id] = w.Data()
	return w, nil
}

func (s *shelf) ForgetGuest(context.Context, kernel.Actor) error { return nil }

func TestService(t *testing.T) {
	ctx, me := t.Context(), kernel.Actor{ID: uuid.New()}
	st := &shelf{works: map[string]Data{}}
	now := noon
	s := &Service{Store: st, Catalogue: st, Now: func() time.Time { now = now.Add(time.Second); return now }}

	o, err := s.Overview(ctx, me)
	if err != nil || o.Latest != "" || o.Continue["a"] != "a/1" || o.States["a/1"] != Untouched {
		t.Fatalf("new learner: %+v %v", o, err)
	}
	w, err := s.Save(ctx, me, "a/1", "mine", 0)
	if err != nil || w.Data().Version != 1 {
		t.Fatal(w, err)
	}
	if again, err := s.Save(ctx, me, "a/1", "mine", 1); err != nil || again.Data().Version != 1 {
		t.Errorf("the same text is no new version: %v %v", again, err)
	}
	if _, err := s.Save(ctx, me, "a/1", "from elsewhere", 0); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("based on an old one: %v", err)
	}

	// Typing goes on while the run succeeds: both must survive.
	st.overtake = 2
	if err := s.Solved(ctx, me, "a/1"); err != nil {
		t.Fatal(err)
	}
	if d := st.works["a/1"]; d.SolvedAt.IsZero() || d.Source != "typed meanwhile" || d.Version != 3 {
		t.Errorf("%+v", d)
	}
	if err := s.Solved(ctx, me, "b/1"); err != nil {
		t.Fatal(err)
	}
	o, _ = s.Overview(ctx, me)
	if o.Latest != "b" || o.Continue["a"] != "a/2" || o.States["a/1"] != Solved {
		t.Errorf("%+v", o)
	}
	if _, ok := o.Continue["b"]; ok {
		t.Error("course b is done")
	}
	if _, err := s.Save(ctx, kernel.Actor{Guest: true}, "a/1", "x", 0); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("a guest saved on the server: %v", err)
	}
	if _, _, err := s.Open(ctx, me, "none"); !kernel.Is(err, kernel.NotFound) {
		t.Error(err)
	}
}

type herald []Data

func (h *herald) Changed(_ kernel.Actor, w *Work) { *h = append(*h, w.Data()) }

func TestChangesAreAnnounced(t *testing.T) {
	ctx, me := t.Context(), kernel.Actor{ID: uuid.New()}
	st, h := &shelf{works: map[string]Data{}}, &herald{}
	s := &Service{Store: st, Catalogue: st, Now: func() time.Time { return noon }, Announcer: h}

	if _, err := s.Save(ctx, me, "a/1", "mine", 0); err != nil {
		t.Fatal(err)
	}
	if _, err := s.Save(ctx, me, "a/1", "mine", 1); err != nil {
		t.Fatal(err)
	}
	if _, err := s.Save(ctx, me, "a/1", "old", 0); !kernel.Is(err, kernel.Conflict) {
		t.Fatal(err)
	}
	if err := s.Solved(ctx, me, "a/1"); err != nil {
		t.Fatal(err)
	}
	if err := s.Solved(ctx, kernel.Actor{Guest: true, ID: uuid.New()}, "a/2"); err != nil {
		t.Fatal(err)
	}
	// The save, then the success; not the unchanged text, the refusal or the guest.
	if len(*h) != 2 || (*h)[0].Version != 1 || (*h)[0].Source != "mine" || (*h)[1].SolvedAt.IsZero() {
		t.Errorf("%+v", *h)
	}
}

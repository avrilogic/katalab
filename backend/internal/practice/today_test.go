package practice

import (
	"slices"
	"strings"
	"testing"
	"time"

	"katalab/internal/kernel"
)

var (
	named = []Concept{
		{"variables", "Variables", "basics"}, {"ownership", "Ownership", "memory"}, {"lifetimes", "Lifetimes", "memory"},
		{"pointers", "Pointers", "memory"}, {"threads", "Threads", "concurrency"},
	}
	shelf = []Exercise{
		{ID: "r/var1", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"variables"}},
		{ID: "r/var2", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"variables"}},
		{ID: "r/move1", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"ownership"}},
		{ID: "r/move2", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"ownership"}},
		{ID: "r/quiz1", Course: "r", CourseName: "Rustlings", Language: Rust, Quiz: true, Concepts: []string{"ownership", "variables"}},
		{ID: "r/life1", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"lifetimes"}},
		{ID: "r/life2", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"lifetimes"}},
		{ID: "r/move3", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"ownership"}},
		{ID: "r/threads1", Course: "r", CourseName: "Rustlings", Language: Rust, Concepts: []string{"threads", "ownership"}},
		{ID: "c/decl", Course: "c", CourseName: "Clings", Language: C, Concepts: []string{"variables"}},
		{ID: "c/ptr1", Course: "c", CourseName: "Clings", Language: C, Concepts: []string{"pointers"}},
		{ID: "c/ptr2", Course: "c", CourseName: "Clings", Language: C, Concepts: []string{"pointers", "lifetimes"}},
		{ID: "c/dangling", Course: "c", CourseName: "Clings", Language: C, Concepts: []string{"pointers", "lifetimes"}},
	}
	pages = []Explainer{{"lifetimes", []string{"lifetimes"}}, {"threads", []string{"threads"}}, {"ownership", []string{"ownership", "pointers"}}}
)

func targets(list []Entry) []string {
	var t []string
	for _, e := range list {
		t = append(t, e.Target)
	}
	return t
}

func minutes(list []Entry) int {
	n := 0
	for _, e := range list {
		n += e.Minutes
	}
	return n
}

// Story 4, scenario 6: nothing known yet.
func TestStartWithNothingKnown(t *testing.T) {
	p := Fresh()
	p.Language = Rust
	c := Choice{Profile: p, Concepts: named, Exercises: shelf, Explainers: pages}
	list := Pick(Candidates(c), 20, nil)
	if got := targets(list); !slices.Equal(got, []string{"r/var1", "ownership", "r/var2", "r/move1"}) {
		t.Errorf("start: %v", got)
	}
	if list[0].Why != Start || list[0].Reason != "A good place to start in Rustlings." || list[1].Kind != ExplainerEntry {
		t.Errorf("%+v", list[:2])
	}
	// Both languages take turns.
	c.Profile.Language = Both
	if got := targets(Pick(Candidates(c), 10, nil)); !slices.Equal(got, []string{"r/var1", "c/decl", "ownership"}) {
		t.Errorf("both: %v", got)
	}
}

// Story 4, scenario 1: path, gap, explainer, stretch, each with its reason.
func TestWithHistory(t *testing.T) {
	h := &history{at: start}
	h.add("r/var1", RunPassed).add("r/var2", RunPassed).add("r/move1", RunPassed).add("r/move2", RunPassed)
	h.add("r/life1", RunFailed, RunFailed, RunFailed, RunFailed)
	tags := map[string][]Tag{}
	for _, e := range shelf {
		for i, k := range e.Concepts {
			tags[e.ID] = append(tags[e.ID], Tag{k, i == 0})
		}
	}
	solved := map[string]bool{"r/var1": true, "r/var2": true, "r/move1": true, "r/move2": true}
	p := Fresh()
	p.Language = Rust
	c := Choice{Profile: p, Concepts: named, Exercises: shelf, Explainers: pages, Solved: solved,
		Levels: Map(Facts{Actions: h.actions, Tags: tags, Concepts: named}, h.at)}
	all := Candidates(c)
	whys := map[Why]Entry{}
	for _, e := range all {
		if _, ok := whys[e.Why]; !ok {
			whys[e.Why] = e
		}
	}
	if e := whys[Path]; e.Target != "r/quiz1" || e.Minutes != quizMinutes || e.Reason != "The next step in Rustlings." {
		t.Errorf("path: %+v", e)
	}
	if e := whys[Gap]; e.Target != "r/life1" || !strings.HasPrefix(e.Reason, "Lifetimes is where you can gain most. Not solved yet: 1 exercise, after 4 failed runs.") {
		t.Errorf("gap: %+v", e)
	}
	if e := whys[Explain]; e.Target != "lifetimes" || e.Reason != "Lifetimes is still weak; this page shows it step by step." {
		t.Errorf("explain: %+v", e)
	}
	if e := whys[Stretch]; e.Target != "r/move3" || !strings.Contains(e.Reason, "solid in ownership") {
		t.Errorf("stretch: %+v", e)
	}
	for _, m := range Minutes {
		list := Pick(all, m, nil)
		if len(list) < 3 || len(list) > 6 || minutes(list) > m+quizMinutes {
			t.Errorf("%d minutes: %d entries, %d minutes", m, len(list), minutes(list))
		}
	}
	if got := targets(Pick(all, 20, nil)); !slices.Equal(got, []string{"r/quiz1", "r/life1", "lifetimes"}) {
		t.Errorf("20 minutes: %v", got)
	}

	// Story 3, scenario 2: an area that does not matter at all is left out.
	c.Profile.Importance = map[string]int{"memory": 0}
	for _, e := range Candidates(c) {
		if slices.ContainsFunc(named, func(k Concept) bool { return k.ID == e.Concepts[0] && k.Area == "memory" }) {
			t.Errorf("memory does not matter, but %+v", e)
		}
	}
	// And one that matters very much comes first among the gaps.
	c.Profile.Importance = map[string]int{"concurrency": Very}
	c.Levels = append(c.Levels, Level{Concept: "threads", Value: 0.1, Step: Learning})
	if g := slices.IndexFunc(Candidates(c), func(e Entry) bool { return e.Why == Gap }); Candidates(c)[g].Target != "r/threads1" {
		t.Errorf("concurrency very: %+v", Candidates(c)[g])
	}
}

func TestNextAndPick(t *testing.T) {
	cands := []Entry{{Target: "a", Minutes: 4}, {Target: "b", Minutes: 4}, {Target: "c", Minutes: 10}, {Target: "d", Minutes: 4}}
	if e, ok := Next(cands, []Entry{{Target: "a"}, {Target: "b"}}); !ok || e.Target != "c" {
		t.Errorf("%+v %v", e, ok)
	}
	if _, ok := Next(cands, cands); ok {
		t.Error("something after everything")
	}
	// What is done counts for the time; what was taken off does not.
	have := []Entry{{Target: "a", Minutes: 4, State: Done}, {Target: "x", Minutes: 4, State: NotNow}}
	if got := targets(Pick(cands, 10, have)); !slices.Equal(got, []string{"b", "c"}) {
		t.Errorf("%v", got)
	}
}

func TestDay(t *testing.T) {
	entries := []Entry{
		{Kind: ExerciseEntry, Target: "r/var1", State: Open, Reason: "The next step in Rustlings."},
		{Kind: ExplainerEntry, Target: "lifetimes", State: Open},
		{Kind: ExerciseEntry, Target: "r/life1", State: Open},
		{Kind: ExerciseEntry, Target: "r/move1", State: Open},
	}
	d := RestoreDay(DayData{Day: "2026-12-17", Entries: entries, ProfileVersion: 1, Version: 3})
	if err := d.Change(0, NotNow, 2); !kernel.Is(err, kernel.Conflict) {
		t.Errorf("an old version: %v", err)
	}
	if err := d.Change(0, Done, 3); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("an exercise done by hand: %v", err)
	}
	if err := d.Change(1, Easy, 3); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("an explainer too easy: %v", err)
	}
	if err := d.Change(9, NotNow, 3); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("no such entry: %v", err)
	}
	for i, s := range []State{NotNow, Done, Easy} {
		if err := d.Change(i, s, 3); err != nil {
			t.Fatal(err)
		}
	}
	if err := d.Change(0, NotNow, 3); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("twice: %v", err)
	}
	if d.Finished() || !d.Changed() {
		t.Error("finished with one open")
	}
	d.Tick(map[string]bool{"r/move1": true, "r/var1": true}, nil)
	got := d.Data().Entries
	if got[3].State != Done || got[0].State != NotNow || !d.Finished() {
		t.Errorf("after solving: %+v", got)
	}

	// Saved: the next version; the list then waits for no write.
	s := d.Saved()
	if s.Data().Version != 4 || s.Changed() {
		t.Errorf("%+v", s.Data())
	}
	if err := s.Add(Entry{Kind: ExerciseEntry, Target: "r/var2", Reason: "The next step in Rustlings.", State: Open}, 4); err != nil {
		t.Fatal(err)
	}
	if e := s.Data().Entries[4]; e.Why != More || e.Reason != "One more: the next step in Rustlings." || s.Finished() {
		t.Errorf("one more: %+v", e)
	}

	// A new profile: open entries are chosen again, the others stay.
	if !s.Stale(2) || s.Stale(1) {
		t.Error("stale")
	}
	s.Refresh([]Entry{{Target: "r/threads1", State: Open}}, 2)
	if got := targets(s.Data().Entries); !slices.Equal(got, []string{"r/var1", "lifetimes", "r/life1", "r/move1", "r/threads1"}) || s.Data().Note == "" {
		t.Errorf("refreshed: %v %q", got, s.Data().Note)
	}
}

func TestProfile(t *testing.T) {
	areas := []string{"memory", "concurrency"}
	p := Fresh()
	if p.Saved() || p.Of("memory") != Middle || p.Check(areas) != nil {
		t.Errorf("fresh: %+v", p)
	}
	for _, bad := range []Profile{
		{Importance: map[string]int{"memory": 5}, Minutes: 20, Language: Rust},
		{Importance: map[string]int{"cooking": 1}, Minutes: 20, Language: Rust},
		{Minutes: 30, Language: Rust},
		{Minutes: 20, Language: "go"},
	} {
		if err := bad.Check(areas); !kernel.Is(err, kernel.Invalid) {
			t.Errorf("%+v: %v", bad, err)
		}
	}
}

func TestCheckDay(t *testing.T) {
	now := time.Date(2026, 12, 17, 23, 30, 0, 0, time.UTC)
	for day, ok := range map[string]bool{"2026-12-17": true, "2026-12-18": true, "2026-12-16": true, "2026-12-19": false, "17.12.2026": false} {
		if err := CheckDay(day, now); (err == nil) != ok {
			t.Errorf("%s: %v", day, err)
		}
	}
}

func TestTooEasyCounts(t *testing.T) {
	h := (&history{at: start}).add("r/life1", RunFailed).add("r/life2", TooEasy)
	tags := map[string][]Tag{"r/life1": {{"lifetimes", true}}, "r/life2": {{"lifetimes", true}}}
	l := find(t, Map(Facts{Actions: h.actions, Tags: tags, Concepts: named}, h.at), "lifetimes")
	if want := 1 / (1 + 1.0/3); abs(l.Value-want) > 1e-9 || !has(l, "Said 1 exercise was too easy.") {
		t.Errorf("%+v", l)
	}
}

func TestProfileKey(t *testing.T) {
	a := Fresh()
	b := Fresh()
	b.Streak, b.Version = false, 9
	if a.Key() != b.Key() {
		t.Error("the streak or the version changed the key")
	}
	b.Importance = map[string]int{"memory": 0}
	if a.Key() == b.Key() || a.Key() < 0 {
		t.Error("importance did not change the key")
	}
}

// Problems and system design are in no language of the profile: they fit
// every one, take their own minutes and are not brought back for reviews.
func TestEntriesInAnyLanguage(t *testing.T) {
	named := append(slices.Clone(named), Concept{"graphs", "Graphs", "algorithms"})
	any := []Exercise{
		{ID: "algorithms/maze", Course: "algorithms", CourseName: "Algorithms", Minutes: 15, NoReview: true, Concepts: []string{"graphs"}},
	}
	p := Fresh()
	p.Language = C
	c := Choice{Profile: p, Concepts: named, Exercises: append(slices.Clone(shelf), any...), Explainers: pages}
	list := Candidates(c)
	i := slices.IndexFunc(list, func(e Entry) bool { return e.Target == "algorithms/maze" })
	if i < 0 || list[i].Minutes != 15 || list[i].Reason != "A good place to start in Algorithms." {
		t.Fatalf("problem for a C profile: %v", targets(list))
	}
	// The chosen language comes first; any language only after it, unless
	// nothing else matters.
	if list[0].Target != "c/decl" {
		t.Errorf("start: %v", targets(list))
	}
	c.Profile.Importance = map[string]int{"basics": 0, "memory": 0, "concurrency": 0, "algorithms": Very}
	if got := targets(Pick(Candidates(c), 20, nil)); len(got) == 0 || got[0] != "algorithms/maze" {
		t.Errorf("only algorithms matter: %v", got)
	}
	c.Profile = p
	// Solved long ago: no review for it.
	solved := map[string]bool{"algorithms/maze": true}
	at := map[string]time.Time{"algorithms/maze": start}
	h := &history{at: start}
	h.add("algorithms/maze", RunPassed)
	tags := map[string][]Tag{"algorithms/maze": {{"graphs", true}}}
	c.Solved = solved
	c.Reviews = Reviews(Facts{Actions: h.actions, Solved: at, Tags: tags, Concepts: named})
	c.Now = start.AddDate(0, 2, 0)
	if slices.ContainsFunc(Candidates(c), func(e Entry) bool { return e.Why == Again }) {
		t.Error("a problem came back for a review")
	}
}

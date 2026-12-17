package practice

import (
	"slices"
	"strings"
	"testing"
	"time"
)

var (
	start    = time.Date(2026, 12, 1, 9, 0, 0, 0, time.UTC)
	concepts = []Concept{{"ownership", "Ownership", "memory"}, {"lifetimes", "Lifetimes", "memory"}, {"threads", "Threads", "concurrency"}, {"testing", "Testing", "errors"}}
)

// history builds actions one minute apart.
type history struct {
	at      time.Time
	actions []Action
}

func (h *history) add(exercise string, kinds ...Kind) *history {
	for _, k := range kinds {
		h.at = h.at.Add(time.Minute)
		h.actions = append(h.actions, Action{At: h.at, Exercise: exercise, Kind: k})
	}
	return h
}

func (h *history) reset(concept string) *history {
	h.at = h.at.Add(time.Minute)
	h.actions = append(h.actions, Action{At: h.at, Kind: Reset, Concept: concept})
	return h
}

func tags() map[string][]Tag {
	t := map[string][]Tag{
		"r/threads1": {{"threads", true}, {"ownership", false}},
		"r/tests1":   {{"testing", true}},
	}
	for _, e := range []string{"r/move1", "r/move2", "r/move3", "r/move4", "r/move5"} {
		t[e] = []Tag{{"ownership", true}}
	}
	for _, e := range []string{"r/life1", "r/life2", "r/life3"} {
		t[e] = []Tag{{"lifetimes", true}}
	}
	return t
}

func find(t *testing.T, levels []Level, concept string) Level {
	t.Helper()
	i := slices.IndexFunc(levels, func(l Level) bool { return l.Concept == concept })
	if i < 0 {
		t.Fatalf("%s is not on the map: %+v", concept, levels)
	}
	return levels[i]
}

func has(l Level, text string) bool {
	return slices.ContainsFunc(l.Reasons, func(r string) bool { return strings.Contains(r, text) })
}

// The independent test of story 2: five ownership exercises at the first try,
// three lifetime exercises failed several times.
func TestStoryTwo(t *testing.T) {
	h := &history{at: start}
	for _, e := range []string{"r/move1", "r/move2", "r/move3", "r/move4", "r/move5"} {
		h.add(e, RunPassed)
	}
	for _, e := range []string{"r/life1", "r/life2", "r/life3"} {
		h.add(e, RunFailed, RunFailed, RunFailed, RunFailed)
	}
	now := h.at.Add(time.Hour)
	levels := Map(Facts{Actions: h.actions, Tags: tags(), Concepts: concepts}, now)
	own, life := find(t, levels, "ownership"), find(t, levels, "lifetimes")
	if own.Step != Mastered || own.Certainty != High || !has(own, "Solved 5 of 5 at the first try.") {
		t.Errorf("ownership: %+v", own)
	}
	if life.Step != Learning || life.Value != 0 || !has(life, "Not solved yet: 3 exercises, after 12 failed runs.") {
		t.Errorf("lifetimes: %+v", life)
	}
	if !life.LastPractice.Equal(h.at) {
		t.Errorf("last practice %v", life.LastPractice)
	}
	if g := Gains(levels, concepts, nil); !slices.Equal(g, []string{"lifetimes"}) {
		t.Errorf("gains %v", g)
	}
	// The same facts give the same map.
	again := Map(Facts{Actions: h.actions, Tags: tags(), Concepts: concepts}, now)
	if !slices.EqualFunc(levels, again, func(a, b Level) bool {
		return a.Concept == b.Concept && a.Value == b.Value && slices.Equal(a.Reasons, b.Reasons)
	}) {
		t.Error("not the same map twice")
	}
	if slices.ContainsFunc(levels, func(l Level) bool { return l.Concept == "threads" }) {
		t.Error("an untouched concept is on the map")
	}
}

func TestAttemptsHintsTutor(t *testing.T) {
	h := (&history{at: start}).
		add("r/move1", RunFailed, RunPassed).
		add("r/move2", Hint, Tutor, Tutor, RunPassed).
		add("r/move3", RunFailed, RunFailed, RunFailed, RunFailed, RunFailed, RunFailed, RunFailed, RunPassed)
	l := find(t, Map(Facts{Actions: h.actions, Tags: tags(), Concepts: concepts}, h.at), "ownership")
	// 0.85, 1 − 0.15 − 0.2 = 0.65, 0.3
	if want := (0.85 + 0.65 + 0.3) / 3; abs(l.Value-want) > 1e-9 {
		t.Errorf("value %v, want %v", l.Value, want)
	}
	if l.Step != Solid || l.Certainty != High {
		t.Errorf("%+v", l)
	}
	for _, r := range []string{"Solved 1 of 3 at the first try.", "Needed three runs or more on 1 exercise.", "Opened the hint on 1 exercise.", "Asked the tutor twice before solving."} {
		if !has(l, r) {
			t.Errorf("no %q in %q", r, l.Reasons)
		}
	}
}

func TestRunsAfterSolvingDoNotCount(t *testing.T) {
	h := (&history{at: start}).add("r/tests1", RunPassed, RunFailed, RunFailed, Hint, Tutor)
	l := find(t, Map(Facts{Actions: h.actions, Tags: tags(), Concepts: concepts}, h.at), "testing")
	if l.Value != 1 || l.Step != Solid || !has(l, "Only one exercise so far") {
		t.Errorf("%+v", l)
	}
}

func TestSideTagsWeighHalf(t *testing.T) {
	h := (&history{at: start}).add("r/threads1", RunPassed)
	l := find(t, Map(Facts{Actions: h.actions, Tags: tags(), Concepts: concepts}, h.at), "ownership")
	if l.Certainty != Low || l.Value != 1 || l.Step != Solid {
		t.Errorf("%+v", l)
	}
}

func TestSolvedBeforeCounting(t *testing.T) {
	solved := map[string]time.Time{"r/move1": start, "r/move2": start, "r/move3": start.Add(time.Hour)}
	// move3 was solved by a recorded run: that run counts, not the work.
	h := (&history{at: start.Add(time.Hour - 2*time.Minute)}).add("r/move3", RunFailed, RunPassed)
	l := find(t, Map(Facts{Actions: h.actions, Solved: solved, Tags: tags(), Concepts: concepts}, start.Add(2*time.Hour)), "ownership")
	if !has(l, "Solved 2 before KataLab counted attempts.") || !has(l, "Solved 0 of 1 at the first try.") {
		t.Errorf("%q", l.Reasons)
	}
	if want := (0.7*0.5*2 + 0.85) / 2; abs(l.Value-want) > 1e-9 {
		t.Errorf("value %v, want %v", l.Value, want)
	}
}

func TestFading(t *testing.T) {
	h := &history{at: start}
	for _, e := range []string{"r/move1", "r/move2", "r/move3", "r/move4"} {
		h.add(e, RunPassed)
	}
	facts := Facts{Actions: h.actions, Tags: tags(), Concepts: concepts}
	if l := find(t, Map(facts, h.at.Add(20*24*time.Hour)), "ownership"); l.Fading || l.Value != 1 {
		t.Errorf("after 20 days: %+v", l)
	}
	l := find(t, Map(facts, h.at.Add(51*24*time.Hour)), "ownership")
	if !l.Fading || abs(l.Value-0.8) > 1e-9 || l.Step != Solid || !has(l, "Last practice 51 days ago: it is fading.") {
		t.Errorf("after 51 days: %+v", l)
	}
	if l := find(t, Map(facts, h.at.Add(400*24*time.Hour)), "ownership"); abs(l.Value-0.6) > 1e-9 {
		t.Errorf("after a year: %+v", l)
	}
}

func TestReset(t *testing.T) {
	h := (&history{at: start}).
		add("r/life1", RunFailed, RunFailed, RunFailed).
		add("r/threads1", RunFailed, RunFailed, RunFailed).
		add("r/move1", RunPassed).
		reset("lifetimes")
	facts := Facts{Actions: h.actions, Solved: map[string]time.Time{"r/move1": h.at}, Tags: tags(), Concepts: concepts}
	levels := Map(facts, h.at)
	if slices.ContainsFunc(levels, func(l Level) bool { return l.Concept == "lifetimes" }) {
		t.Errorf("lifetimes after its reset: %+v", levels)
	}
	if l := find(t, levels, "ownership"); abs(l.Value-1/1.5) > 1e-9 {
		t.Errorf("ownership keeps what it had: %+v", l)
	}

	h.add("r/life2", RunPassed)
	facts.Actions = h.actions
	l := find(t, Map(facts, h.at.Add(48*time.Hour)), "lifetimes")
	if l.Value != 1 || !has(l, "Started again 2 days ago.") {
		t.Errorf("after the reset: %+v", l)
	}

	h.reset("")
	facts.Actions = h.actions
	if levels := Map(facts, h.at); len(levels) != 0 {
		t.Errorf("after resetting the map: %+v", levels)
	}
}

func TestOnlyOpened(t *testing.T) {
	h := (&history{at: start}).add("r/tests1", Hint)
	l := find(t, Map(Facts{Actions: h.actions, Tags: tags(), Concepts: concepts}, h.at), "testing")
	if l.Step != New || !has(l, "Opened, but not run yet.") {
		t.Errorf("%+v", l)
	}
}

func TestGains(t *testing.T) {
	levels := []Level{
		{Concept: "ownership", Value: 0.1}, {Concept: "lifetimes", Value: 0.3},
		{Concept: "threads", Value: 0.2}, {Concept: "testing", Value: 0},
	}
	if g := Gains(levels, concepts, nil); !slices.Equal(g, []string{"testing", "ownership", "threads"}) {
		t.Errorf("middle importance: %v", g)
	}
	if g := Gains(levels, concepts, map[string]int{"concurrency": 4, "errors": 0}); !slices.Equal(g, []string{"threads", "ownership", "lifetimes"}) {
		t.Errorf("concurrency very, errors not at all: %v", g)
	}
	if g := Gains([]Level{{Concept: "ownership", Value: 0.9}}, concepts, nil); len(g) != 0 {
		t.Errorf("nothing to gain: %v", g)
	}
}

func abs(f float64) float64 { return max(f, -f) }

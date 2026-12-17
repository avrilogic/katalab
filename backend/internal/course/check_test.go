package course

import (
	"math"
	"testing"
	"time"

	"katalab/internal/kernel"
)

func TestCheckRight(t *testing.T) {
	choice := Check{Kind: Choice, Options: []Option{{Text: "a"}, {Text: "b"}}, Correct: 1}
	order := Check{Kind: Order, Items: []string{"x", "y", "z"}}
	estimate := Check{Kind: Estimate, Value: 1000, Factor: 3}
	for _, c := range []struct {
		name  string
		check Check
		a     Answer
		right bool
	}{
		{"choice right", choice, Answer{Choice: 1}, true},
		{"choice wrong", choice, Answer{Choice: 0}, false},
		{"choice out of range", choice, Answer{Choice: 7}, false},
		{"order right", order, Answer{Order: []int{0, 1, 2}}, true},
		{"order swapped", order, Answer{Order: []int{1, 0, 2}}, false},
		{"order short", order, Answer{Order: []int{0, 1}}, false},
		{"order with a repeat", order, Answer{Order: []int{0, 1, 1}}, false},
		{"estimate exact", estimate, Answer{Number: 1000}, true},
		{"estimate at the low edge", estimate, Answer{Number: 1000.0 / 3}, true},
		{"estimate at the high edge", estimate, Answer{Number: 3000}, true},
		{"estimate too low", estimate, Answer{Number: 333}, false},
		{"estimate too high", estimate, Answer{Number: 3001}, false},
		{"estimate zero", estimate, Answer{}, false},
		{"estimate negative", estimate, Answer{Number: -1000}, false},
		{"estimate not a number", estimate, Answer{Number: math.NaN()}, false},
		{"estimate infinite", estimate, Answer{Number: math.Inf(1)}, false},
		{"unknown kind", Check{Kind: "riddle"}, Answer{}, false},
	} {
		if got := c.check.Right(c.a); got != c.right {
			t.Errorf("%s: %v", c.name, got)
		}
	}
}

func TestComplete(t *testing.T) {
	l := DesignLesson{Checks: []Check{
		{ID: "a", Kind: Choice, Options: []Option{{}, {}}, Correct: 0},
		{ID: "b", Kind: Estimate, Value: 10, Factor: 2},
	}}
	w := NewWork(Exercise{ID: "system-design/x", Lesson: &l})
	if _, err := w.Complete(l, map[string]Answer{"a": {Choice: 0}}, noon); !kernel.Is(err, kernel.Invalid) || w.State() == Solved {
		t.Errorf("a check without an answer: %v, %s", err, w.State())
	}
	if _, err := w.Complete(l, map[string]Answer{"a": {Choice: 0}, "b": {Number: 30}}, noon); !kernel.Is(err, kernel.Invalid) || w.State() == Solved {
		t.Errorf("a wrong answer: %v, %s", err, w.State())
	}
	right := map[string]Answer{"a": {Choice: 0}, "b": {Number: 12}}
	if first, err := w.Complete(l, right, noon); err != nil || !first || w.State() != Solved {
		t.Errorf("all right: %v, %v, %s", first, err, w.State())
	}
	if first, err := w.Complete(l, right, noon.Add(time.Hour)); err != nil || first || !w.Data().SolvedAt.Equal(noon) {
		t.Errorf("again: %v, %v", first, err)
	}
}

func TestTickAndExample(t *testing.T) {
	task := DesignTask{Example: `{"v":1}`}
	w := NewWork(Exercise{ID: "system-design/t", Source: EmptyDesign, Task: &task})
	if _, err := w.Tick(true, noon); !kernel.Is(err, kernel.Precondition) || w.State() == Solved {
		t.Errorf("a tick while the tutor can review: %v", err)
	}
	for _, empty := range []string{"", EmptyDesign, "not json", `{"steps":{"api":"  "},"diagram":{"boxes":[]}}`} {
		if _, err := w.Example(task, empty); !kernel.Is(err, kernel.Precondition) {
			t.Errorf("the example for %q: %v", empty, err)
		}
	}
	for _, mine := range []string{`{"steps":{"api":"POST /links"}}`, `{"diagram":{"boxes":[{"id":"a"}]}}`} {
		if ex, err := w.Example(task, mine); err != nil || ex != task.Example {
			t.Errorf("the example after submitting %q: %v", mine, err)
		}
	}
	if first, err := w.Tick(false, noon); err != nil || !first || w.State() != Solved {
		t.Errorf("a tick without the tutor: %v %v", first, err)
	}
	if ex, err := w.Example(task, ""); err != nil || ex != task.Example {
		t.Errorf("the example once done: %v", err)
	}
}

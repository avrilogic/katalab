package course

import (
	"encoding/json"
	"math"
	"strings"
	"time"

	"katalab/internal/kernel"
)

// Lessons and tasks of the system design course (spec 010).

// CheckKind is how a check is answered.
type CheckKind string

// The kinds of checks.
const (
	// Choice: one of a few options.
	Choice CheckKind = "choice"
	// Order: the items brought into their order.
	Order CheckKind = "order"
	// Estimate: a number within a factor of the answer.
	Estimate CheckKind = "estimate"
)

// Option of a choice, with why it is right or wrong.
type Option struct{ Text, Why string }

// Check is a short question after a lesson, checked by rules.
type Check struct {
	ID       string
	Kind     CheckKind
	Question string
	// Options and Correct, the index of the right one, for a choice.
	Options []Option
	Correct int
	// Items in their right order, for an order.
	Items []string
	// Value, Factor and Unit for an estimate: right is Value/Factor to
	// Value*Factor. Worked is the calculation, in Markdown.
	Value, Factor float64
	Unit, Worked  string
	// Why explains the answer of an order or an estimate.
	Why string
}

// Answer to a check: the index of an option, the indexes of the items in the
// learner's order, or a number.
type Answer struct {
	Choice int
	Order  []int
	Number float64
}

// Right reports whether a is the answer.
func (c Check) Right(a Answer) bool {
	switch c.Kind {
	case Choice:
		return a.Choice == c.Correct
	case Order:
		if len(a.Order) != len(c.Items) {
			return false
		}
		for i, n := range a.Order {
			if n != i {
				return false
			}
		}
		return true
	case Estimate:
		n := a.Number
		if math.IsNaN(n) || math.IsInf(n, 0) || n <= 0 {
			return false
		}
		return n >= c.Value/c.Factor && n <= c.Value*c.Factor
	}
	return false
}

// DesignLesson is a lesson: a model in the web app, the rule to remember and
// checks.
type DesignLesson struct {
	Question, Summary, Rule string
	Checks                  []Check
}

// Complete solves a lesson whose checks are all answered right and reports
// whether this was the first time.
func (w *Work) Complete(l DesignLesson, answers map[string]Answer, now time.Time) (bool, error) {
	for i, c := range l.Checks {
		a, ok := answers[c.ID]
		if !ok || !c.Right(a) {
			return false, kernel.Fail(kernel.Invalid, "the answer to question %d is not right yet", i+1)
		}
	}
	return w.Solve(now), nil
}

// DesignTask gives a product and its requirements; the learner works
// through fixed steps and draws a diagram (stories 3 and 4).
type DesignTask struct {
	// Product is Markdown.
	Product                   string
	Functional, NonFunctional []string
	Steps                     []DesignStep
	MaxBoxes, MaxArrows       int
	Rubric                    []RubricPoint
	// Example is one possible design, in the form of a work's text. It goes
	// to the page only after a submission or once the task is done (FR-008).
	Example string
}

// DesignStep of a task; Prompt says what this task wants in it.
type DesignStep struct{ ID, Title, Prompt string }

// Steps are the steps of every design task, in their order.
var Steps = []DesignStep{
	{ID: "requirements", Title: "Requirements"},
	{ID: "estimates", Title: "Estimates"},
	{ID: "api", Title: "Interface"},
	{ID: "data", Title: "Data model"},
	{ID: "diagram", Title: "High-level design"},
	{ID: "deep", Title: "Deep dive"},
	{ID: "tradeoffs", Title: "Trade-offs"},
}

// RubricPoint is what a review looks for: a must-have or a good idea, and the
// lesson that explains it.
type RubricPoint struct {
	ID, Text string
	Must     bool
	Lesson   string
}

// EmptyDesign is the original text of every task: nothing written, nothing
// drawn.
const EmptyDesign = `{"v":1,"steps":{},"diagram":{"boxes":[],"arrows":[]}}`

// Tick completes a task by the learner's own word, after they have compared
// their design with the rubric and the example. Only when the tutor cannot
// review it (story 4.5).
func (w *Work) Tick(canReview bool, now time.Time) (bool, error) {
	if canReview {
		return false, kernel.Fail(kernel.Precondition, "the tutor can review this design; submit it for a review")
	}
	return w.Solve(now), nil
}

// Example returns the example design to who has done the task or submits a
// design that is not empty (FR-008).
func (w *Work) Example(t DesignTask, submitted string) (string, error) {
	if w.State() != Solved && !drawnOrWritten(submitted) {
		return "", kernel.Fail(kernel.Precondition, "the example appears once you have submitted a design of your own")
	}
	return t.Example, nil
}

// drawnOrWritten reports whether a design has a box or a step with text.
func drawnOrWritten(source string) bool {
	var d struct {
		Steps   map[string]string `json:"steps"`
		Diagram struct {
			Boxes []json.RawMessage `json:"boxes"`
		} `json:"diagram"`
	}
	if json.Unmarshal([]byte(source), &d) != nil {
		return false
	}
	if len(d.Diagram.Boxes) > 0 {
		return true
	}
	for _, s := range d.Steps {
		if strings.TrimSpace(s) != "" {
			return true
		}
	}
	return false
}

// Package course is learning: which exercises there are, what somebody has
// typed into them and what is solved.
package course

import (
	"strings"
	"time"
	"unicode/utf8"

	"katalab/internal/kernel"
)

// MaxSource is the largest source text in bytes, the same as for a run.
const MaxSource = 64 << 10

// Course is a collection of exercises in one language.
type Course struct {
	ID, Name, Description, Language string
	Origin, License, Credits        string
	Lessons                         []Lesson
	// Kind is "exercises", "problems" for the algorithms course (spec 009) or
	// "design" for system design (spec 010).
	Kind string
}

// Lesson is a group of exercises with an introduction in Markdown.
type Lesson struct {
	ID, Name, Intro string
	Exercises       []Exercise
	// Requires are the lessons before it on a roadmap (spec 009).
	Requires []string
}

// Exercise is one source text to work on.
type Exercise struct {
	ID, Name, Language string
	// Description is one sentence, Hint is Markdown; either may be empty.
	Description, Hint string
	// Intro is the one of its lesson.
	Intro            string
	Source, Solution string
	// Concepts it trains, the main one first.
	Concepts []string
	// Problem is set for a problem: on a summary in a lesson, whose id has no
	// language, and on each of its languages, which are the exercises that
	// are opened, saved and solved (algorithms/<problem>/<language>).
	Problem *Problem
	// Lesson or Task is set in the system design course (spec 010).
	Lesson *DesignLesson
	Task   *DesignTask
}

// Problem is what a problem of the algorithms course adds.
type Problem struct {
	ID, Title, Difficulty, Classic, Limits string
	Languages                              []string
	Examples                               []Example
	// Explanation of the idea, shown with the solution.
	Explanation string
}

// Example is a case shown on the page.
type Example struct{ Input, Expected, Explanation string }

// Variant is the exercise id of a problem in one language.
func (p Problem) Variant(course, language string) string { return course + "/" + p.ID + "/" + language }

// Area is a group of concepts.
type Area struct{ ID, Name, About string }

// Concept is an idea that exercises train.
type Concept struct{ ID, Name, Area, Explanation string }

// Explainer is a page of the web app and the concepts it explains.
type Explainer struct {
	ID       string
	Concepts []string
}

// State of a work.
type State string

// The states.
const (
	Untouched State = "untouched"
	Started   State = "started"
	Solved    State = "solved"
)

// Data is what a store keeps of a work.
type Data struct {
	ExerciseID string
	Source     string
	// Version of the source: it grows with every change that is saved. 0 is
	// the original, also if that was solved as it is.
	Version   int64
	ChangedAt time.Time
	// SolvedAt is the first time; zero if it never was.
	SolvedAt time.Time
}

// StateFor tells the state, given the original source.
func (d Data) StateFor(original string) State {
	switch {
	case !d.SolvedAt.IsZero():
		return Solved
	case d.Version == 0 || d.Source == original:
		return Untouched
	}
	return Started
}

// Work is what one account has for one exercise. It is the aggregate of this
// module; a change goes through its methods.
type Work struct {
	d        Data
	original string
	written  bool
}

// NewWork returns the work nobody has begun.
func NewWork(e Exercise) *Work {
	return &Work{d: Data{ExerciseID: e.ID, Source: e.Source}, original: e.Source}
}

// Restore is for stores.
func Restore(e Exercise, d Data) *Work { return &Work{d: d, original: e.Source} }

// Saved is for stores: the same work as it is after writing it.
func (w *Work) Saved() *Work {
	saved := *w
	if w.written {
		saved.d.Version, saved.written = w.d.Version+1, false
	}
	return &saved
}

// Data returns a copy.
func (w *Work) Data() Data { return w.d }

// State of the work.
func (w *Work) State() State { return w.d.StateFor(w.original) }

// Write replaces the source, if version is the one the writer has read.
func (w *Work) Write(source string, version int64, now time.Time) error {
	if version != w.d.Version {
		return kernel.Fail(kernel.Conflict, "there is a newer version of your code")
	}
	if len(source) > MaxSource {
		return kernel.Fail(kernel.Invalid, "the source text is larger than %d KiB and is not saved", MaxSource>>10)
	}
	if !utf8.ValidString(source) || strings.ContainsRune(source, 0) {
		return kernel.Fail(kernel.Invalid, "the source is not a text in UTF-8")
	}
	w.d.Source, w.d.ChangedAt, w.written = source, now, true
	return nil
}

// Solve notes the first success and reports whether this was it. It leaves
// the source alone: saving is the page's work, and it may have a newer text.
func (w *Work) Solve(now time.Time) bool {
	if !w.d.SolvedAt.IsZero() {
		return false
	}
	if w.d.Version == 0 {
		w.d.ChangedAt = now
	}
	w.d.SolvedAt = now
	return true
}

// Solution returns the model solution to who has solved the exercise; for a
// problem, in the language of this work (FR-013).
func (w *Work) Solution(e Exercise) (string, error) {
	if w.State() != Solved {
		return "", kernel.Fail(kernel.Precondition, "the solution appears once you have solved the exercise")
	}
	return e.Solution, nil
}

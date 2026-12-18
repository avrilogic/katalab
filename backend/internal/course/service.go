package course

import (
	"context"
	"slices"
	"strings"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Service holds the use cases of learning.
type Service struct {
	Store     Store
	Catalogue Catalogue
	Now       kernel.Clock
	// Announcer may be nil; then the other pages learn of a change when they
	// load again.
	Announcer Announcer
	// CanReview may be nil: then no design task is reviewed and a learner's
	// own tick completes it. It tells whether the tutor can review a design
	// of the actor now.
	CanReview func(ctx context.Context, actor kernel.Actor) (bool, error)
	// Languages may be nil. It names the languages the runners check now;
	// a problem is offered in those only.
	Languages func(ctx context.Context) []string
	// Completed may be nil. It is told when a lesson or a design task is
	// done for the first time, which counts like a passed run elsewhere.
	Completed func(ctx context.Context, actor kernel.Actor, id string)
}

// completed passes a first completion on.
func (s *Service) completed(ctx context.Context, actor kernel.Actor, id string, err error) {
	if err == nil && s.Completed != nil {
		s.Completed(ctx, actor, id)
	}
}

// available filters the languages of a problem by what the runners check.
func (s *Service) available(ctx context.Context, all []string) []string {
	if s.Languages == nil {
		return all
	}
	now := s.Languages(ctx)
	var out []string
	for _, l := range all {
		if slices.Contains(now, l) {
			out = append(out, l)
		}
	}
	return out
}

// saved has the store keep w and tells the other pages.
func (s *Service) saved(ctx context.Context, actor kernel.Actor, w *Work) (*Work, error) {
	w, err := s.Store.Save(ctx, actor, w)
	if err == nil && s.Announcer != nil && !actor.Guest {
		s.Announcer.Changed(actor, w)
	}
	return w, err
}

// Overview is every course with the actor's progress.
type Overview struct {
	Courses []Course
	States  map[string]State
	// Continue is, for each course, the exercise to go on with; none for a
	// course that is solved completely.
	Continue map[string]string
	// Latest is the course the actor worked on last; empty for a new one.
	Latest string
	// Languages of the problems courses, as far as the runners check them.
	Languages map[string][]string
	Areas     []Area
	// Concepts are those the exercises name.
	Concepts   []Concept
	Explainers []Explainer
}

// Overview returns all courses with the progress of the actor.
func (s *Service) Overview(ctx context.Context, actor kernel.Actor) (Overview, error) {
	works, err := s.Store.List(ctx, actor)
	if err != nil {
		return Overview{}, err
	}
	o := Overview{Courses: s.Catalogue.Courses(), States: map[string]State{}, Continue: map[string]string{}}
	o.Areas, o.Concepts = s.Catalogue.Concepts()
	o.Explainers = s.Catalogue.Explainers()
	o.Languages = map[string][]string{}
	// The assembly course comes once a runner checks assembly (spec 011);
	// the older courses stay listed while no runner answers.
	if s.Languages != nil && !slices.Contains(s.Languages(ctx), "asm") {
		o.Courses = slices.DeleteFunc(slices.Clone(o.Courses), func(c Course) bool { return c.Language == "asm" })
	}
	for _, c := range o.Courses {
		if c.Kind == "problems" {
			o.Languages[c.ID] = s.available(ctx, []string{"rust", "c", "go", "python", "cpp"})
		}
	}
	var latest time.Time
	for _, c := range o.Courses {
		list := exercises(c)
		last, at := -1, time.Time{}
		for i, e := range list {
			w := works[e.ID]
			o.States[e.ID] = w.StateFor(e.Source)
			if e.Problem != nil {
				// A problem counts once, solved in any language (FR-012).
				w, o.States[e.ID] = Data{}, Untouched
				for _, l := range e.Problem.Languages {
					v := works[e.Problem.Variant(c.ID, l)]
					switch v.StateFor("") {
					case Solved:
						o.States[e.ID] = Solved
					case Started:
						if o.States[e.ID] != Solved {
							o.States[e.ID] = Started
						}
					}
					if v.ChangedAt.After(w.ChangedAt) {
						w.ChangedAt = v.ChangedAt
					}
				}
			}
			if !w.ChangedAt.IsZero() && !w.ChangedAt.Before(at) {
				last, at = i, w.ChangedAt
			}
		}
		if last >= 0 && !at.Before(latest) {
			o.Latest, latest = c.ID, at
		}
		if next := proceed(list, o.States, last); next != "" {
			o.Continue[c.ID] = next
		}
	}
	return o, nil
}

func exercises(c Course) []Exercise {
	var list []Exercise
	for _, l := range c.Lessons {
		list = append(list, l.Exercises...)
	}
	return list
}

// proceed returns the exercise worked on last, or if that is solved the next
// unsolved one after it, or the first unsolved one.
func proceed(list []Exercise, states map[string]State, last int) string {
	for i := range list {
		e := list[(max(last, 0)+i)%len(list)]
		if states[e.ID] != Solved {
			return e.ID
		}
	}
	return ""
}

// Open returns an exercise and what the actor has for it. A problem names
// only the languages the runners check now.
func (s *Service) Open(ctx context.Context, actor kernel.Actor, id string) (Exercise, *Work, error) {
	e, ok := s.Catalogue.Exercise(id)
	if !ok {
		return Exercise{}, nil, kernel.Fail(kernel.NotFound, "there is no exercise %q", id)
	}
	if e.Problem != nil {
		p := *e.Problem
		p.Languages = s.available(ctx, p.Languages)
		e.Problem = &p
	}
	w, err := s.Store.Get(ctx, actor, e)
	return e, w, err
}

// Save keeps a source text. version is the one it is based on.
func (s *Service) Save(ctx context.Context, actor kernel.Actor, id, source string, version int64) (*Work, error) {
	if actor.Guest {
		return nil, kernel.Fail(kernel.Precondition, "the code of guests stays in their browser")
	}
	_, w, err := s.Open(ctx, actor, id)
	if err != nil {
		return nil, err
	}
	if w.Data().Version == version && w.Data().Source == source {
		return w, nil
	}
	if err := w.Write(source, version, s.Now()); err != nil {
		return nil, err
	}
	return s.saved(ctx, actor, w)
}

// Solved notes that the actor's code has passed its run.
func (s *Service) Solved(ctx context.Context, actor kernel.Actor, id string) error {
	// The page may save at the same moment; then the work is read again.
	for try := 0; ; try++ {
		_, w, err := s.Open(ctx, actor, id)
		if err != nil {
			return err
		}
		if !w.Solve(s.Now()) {
			return nil
		}
		if _, err = s.saved(ctx, actor, w); !kernel.Is(err, kernel.Conflict) || try == 4 {
			return err
		}
	}
}

// CompleteLesson solves a lesson whose checks the actor has all answered
// right; the page has checked them already, this checks again.
func (s *Service) CompleteLesson(ctx context.Context, actor kernel.Actor, id string, answers map[string]Answer) (*Work, error) {
	for try := 0; ; try++ {
		e, w, err := s.Open(ctx, actor, id)
		if err != nil {
			return nil, err
		}
		if e.Lesson == nil {
			return nil, kernel.Fail(kernel.Invalid, "%q is not a lesson", id)
		}
		first, err := w.Complete(*e.Lesson, answers, s.Now())
		if err != nil || !first {
			return w, err
		}
		if w, err = s.saved(ctx, actor, w); !kernel.Is(err, kernel.Conflict) || try == 4 {
			s.completed(ctx, actor, id, err)
			return w, err
		}
	}
}

// TickDesign completes a design task by the actor's own word, which counts
// only where the tutor cannot review it.
func (s *Service) TickDesign(ctx context.Context, actor kernel.Actor, id string) (*Work, error) {
	can := false
	if s.CanReview != nil && !actor.Guest {
		var err error
		if can, err = s.CanReview(ctx, actor); err != nil {
			return nil, err
		}
	}
	for try := 0; ; try++ {
		e, w, err := s.Open(ctx, actor, id)
		if err != nil {
			return nil, err
		}
		if e.Task == nil {
			return nil, kernel.Fail(kernel.Invalid, "%q is not a design task", id)
		}
		first, err := w.Tick(can, s.Now())
		if err != nil || !first {
			return w, err
		}
		if w, err = s.saved(ctx, actor, w); !kernel.Is(err, kernel.Conflict) || try == 4 {
			s.completed(ctx, actor, id, err)
			return w, err
		}
	}
}

// DesignExample returns the example design and the rubric of a task, once
// the actor has done it or submits a design of their own.
func (s *Service) DesignExample(ctx context.Context, actor kernel.Actor, id, submitted string) (string, []RubricPoint, error) {
	e, w, err := s.Open(ctx, actor, id)
	if err != nil {
		return "", nil, err
	}
	if e.Task == nil {
		return "", nil, kernel.Fail(kernel.Invalid, "%q is not a design task", id)
	}
	example, err := w.Example(*e.Task, submitted)
	if err != nil {
		return "", nil, err
	}
	return example, e.Task.Rubric, nil
}

// Adopt moves what a guest has solved into the actor's account and returns
// how much it was.
func (s *Service) Adopt(ctx context.Context, actor, guest kernel.Actor) (int, error) {
	if !guest.Guest || guest.ID == uuid.Nil() {
		return 0, nil
	}
	works, err := s.Store.List(ctx, guest)
	if err != nil {
		return 0, err
	}
	for id := range works {
		// An exercise that no longer exists is no loss.
		if err := s.Solved(ctx, actor, id); err != nil && !kernel.Is(err, kernel.NotFound) {
			return 0, err
		}
	}
	return len(works), s.Store.ForgetGuest(ctx, guest)
}

// Solution returns the model solution, and for a problem the explanation
// of its idea.
func (s *Service) Solution(ctx context.Context, actor kernel.Actor, id string) (source, explanation string, err error) {
	e, w, err := s.Open(ctx, actor, id)
	if err != nil {
		return "", "", err
	}
	if source, err = w.Solution(e); err == nil && e.Problem != nil {
		explanation = e.Problem.Explanation
	}
	return source, explanation, err
}

// SolvedIn returns the languages in which the actor has solved a problem.
func (s *Service) SolvedIn(ctx context.Context, actor kernel.Actor, e Exercise) ([]string, error) {
	if e.Problem == nil {
		return nil, nil
	}
	works, err := s.Store.List(ctx, actor)
	course, _, _ := strings.Cut(e.ID, "/")
	var out []string
	for _, l := range e.Problem.Languages {
		if !works[e.Problem.Variant(course, l)].SolvedAt.IsZero() {
			out = append(out, l)
		}
	}
	return out, err
}

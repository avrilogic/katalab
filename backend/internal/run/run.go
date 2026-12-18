// Package run is the backend's side of checking a solution: which exercise,
// who waits, which runner. Executing code is the runner's work (module
// check); nothing here ever does.
package run

import (
	"context"
	"errors"
	"slices"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"katalab/internal/kernel"
)

// MaxSource is the largest source text in bytes; the runner has the same.
const MaxSource = 64 << 10

// Solved is the runner's word for success, the only one this core needs.
const Solved = "solved"

// statusAge is how long a runner's word about itself counts.
const statusAge = 2 * time.Second

// Exercise says how a solution is checked.
type Exercise struct {
	ID, Language          string
	HasTests, StrictLints bool
	// Files the program reads, and warnings that do not count.
	Files map[string]string
	Relax []string
	// Problem is set for a problem of the algorithms course (spec 009).
	Problem *Problem
}

// Job is what a runner gets.
type Job struct {
	Exercise Exercise
	Source   string
	// Assembly, if set, asks for the compiler's listing at this level
	// instead of a run (spec 011, story 3).
	Assembly string
}

// Result is what a runner answers. Verdict and Kind are its words; rpc
// translates them.
type Result struct {
	Verdict, Limit string
	Steps          []Step
	// For a problem: each case that ran, how many passed of how many, and
	// the first that failed.
	Cases         []CaseResult
	Passed, Total int
	Failed        int
	// Complexity the problem expects, for "too slow".
	Complexity string
	// Assembly is the listing of a job with Assembly set; Cut says it was
	// longer than the runner's budget.
	Assembly string
	Cut      bool
	// TraceText is what the runner sent for the stepper; Trace is that,
	// checked (spec 011, story 2).
	TraceText string
	Trace     *Trace
}

// Step is one command the runner ran.
type Step struct {
	Kind, Output string
	Truncated    bool
	Duration     time.Duration
}

// Status is a runner's word about itself.
type Status struct {
	Ready    bool
	Capacity int
	// Languages it checks; empty for a runner from before Go and Python.
	Languages []string
}

// Runner checks jobs on some machine.
type Runner interface {
	// Check returns a refusal only for a job that is wrong in itself. Any
	// other error means that the runner is lost. If ctx ends, so does the job.
	Check(ctx context.Context, j Job) (Result, error)
	// Status answers within a second, or not at all.
	Status(ctx context.Context) (Status, error)
}

// Catalogue knows the exercises.
type Catalogue interface {
	Exercise(id string) (Exercise, bool)
}

// Harness writes the program that checks cases of a problem in a language:
// the learner's source and files beside it.
type Harness interface {
	Compose(language, source string, p Problem, cases []int, marker string) (string, map[string]string, error)
}

// Recorder is told of every run that ended with a verdict, and whether it
// solved the exercise. reviewFor is set for a review run (spec 008).
type Recorder interface {
	Ran(ctx context.Context, actor kernel.Actor, exercise string, solved bool, reviewFor string) error
}

// Progress of a run: the outlook while it waits, the zero one once it runs.
type Progress func(Outlook) error

// Service checks solutions. Its line lives in memory, as the service is one
// process; a restart loses who waits.
type Service struct {
	// Nonce makes the marker of a harness's lines; it must not be guessable
	// from the source. Set by the wiring.
	Nonce func() string
	// Harness writes the programs of problems; set by the wiring.
	Harness Harness

	catalogue Catalogue
	recorder  Recorder
	runners   []Runner
	now       kernel.Clock

	mu      sync.Mutex
	line    *Line
	entries map[*Ticket]entry
	// languages of each runner, by its place.
	languages map[int][]string
	// usual is how long a run of each language takes.
	usual map[string]time.Duration
	asked time.Time
}

type entry struct {
	// changed gets a value when the place in the line may be another one.
	changed chan struct{}
	end     context.CancelCauseFunc
}

// New returns a service in front of the runners.
func New(c Catalogue, rec Recorder, runners []Runner, now kernel.Clock) *Service {
	return &Service{catalogue: c, recorder: rec, runners: runners, now: now, line: NewLine(len(runners)), entries: map[*Ticket]entry{}, usual: map[string]time.Duration{}}
}

var (
	errReplaced = kernel.Fail(kernel.Conflict, "a newer run has replaced this one")
	errLost     = kernel.Fail(kernel.Unavailable, "the run was interrupted; please run it again")
)

// Check runs a source text against an exercise and reports on the way where
// it stands.
// address is the caller's network address, for the limits of guests.
// reviewFor is set for a review run: the exercise the review is for.
// submit: for a problem, every case runs and may solve it; otherwise only
// the examples run, and nothing is noted.
func (s *Service) Check(ctx context.Context, actor kernel.Actor, address, exercise, source, reviewFor string, submit bool, progress Progress) (Result, error) {
	res, err := s.check(ctx, Who{ID: actor.ID, Guest: actor.Guest, Address: address}, exercise, source, submit, "", progress)
	if e, _ := s.catalogue.Exercise(exercise); e.Problem != nil && !submit {
		return res, err
	}
	if err == nil {
		// Also if the page was closed in the last moment.
		err = s.recorder.Ran(context.WithoutCancel(ctx), actor, exercise, res.Verdict == Solved, reviewFor)
	}
	return res, err
}

// Passes reports whether the exercise passes with this source, without
// solving it. It stands in the line beside the actor's own run, not in its
// place.
func (s *Service) Passes(ctx context.Context, actor kernel.Actor, address, exercise, source string) (bool, error) {
	beside := actor.ID
	beside[0] ^= 0xff
	res, err := s.check(ctx, Who{ID: beside, Guest: actor.Guest, Address: address}, exercise, source, true, "", func(Outlook) error { return nil })
	return res.Verdict == Solved, err
}

// ShowAssembly compiles the source of a C or Rust exercise to assembly at
// level "0", "1" or "2", and runs nothing (spec 011, story 3). It waits in
// the line beside the actor's own run and is noted nowhere.
func (s *Service) ShowAssembly(ctx context.Context, actor kernel.Actor, address, exercise, source, level string) (Result, error) {
	if level != "0" && level != "1" && level != "2" {
		return Result{}, kernel.Fail(kernel.Invalid, "the level of optimization is 0, 1 or 2, not %q", level)
	}
	e, ok := s.catalogue.Exercise(exercise)
	if !ok {
		return Result{}, kernel.Fail(kernel.NotFound, "there is no exercise %q", exercise)
	}
	if e.Problem != nil || (e.Language != "c" && e.Language != "rust") {
		return Result{}, kernel.Fail(kernel.Invalid, "the assembly can be shown for exercises in C and Rust only")
	}
	// A runner from before spec 011 would run the program instead.
	if !slices.Contains(s.Languages(ctx), "asm") {
		return Result{}, kernel.Fail(kernel.Unavailable, "showing the assembly is not available at the moment; try again later")
	}
	beside := actor.ID
	beside[0] ^= 0x0f
	return s.check(ctx, Who{ID: beside, Guest: actor.Guest, Address: address}, exercise, source, false, level, func(Outlook) error { return nil })
}

func (s *Service) check(ctx context.Context, who Who, exercise, source string, submit bool, assembly string, progress Progress) (Result, error) {
	e, ok := s.catalogue.Exercise(exercise)
	if !ok {
		return Result{}, kernel.Fail(kernel.NotFound, "there is no exercise %q", exercise)
	}
	if err := checkSource(source); err != nil {
		return Result{}, err
	}
	s.askRunners(ctx)

	ctx, end := context.WithCancelCause(ctx)
	defer end(nil)
	t, changed, err := s.enter(who, e.Language, end)
	if err != nil {
		return Result{}, err
	}
	defer s.leave(t)

	// The estimate changes with time alone, too.
	again := time.NewTicker(time.Second)
	defer again.Stop()
	last := Outlook{Position: -1}
	for {
		outlook, runner, ready := s.look(t)
		if ctx.Err() != nil {
			return Result{}, context.Cause(ctx)
		}
		if !ready && runner == nil {
			return Result{}, unavailable()
		}
		if outlook != last {
			last = outlook
			if err := progress(outlook); err != nil {
				return Result{}, err
			}
		}
		if runner != nil {
			if e.Problem == nil {
				res, err := s.run(ctx, t, runner, Job{Exercise: e, Source: source, Assembly: assembly})
				if res.TraceText != "" {
					res.Trace = ParseTrace(res.TraceText, strings.Count(source, "\n")+1)
					res.TraceText = ""
				}
				return res, err
			}
			return s.problem(ctx, t, runner, e, source, submit)
		}
		select {
		case <-ctx.Done():
			return Result{}, context.Cause(ctx)
		case <-changed:
		case <-again.C:
		}
	}
}

func checkSource(source string) error {
	switch {
	case strings.TrimSpace(source) == "":
		return kernel.Fail(kernel.Invalid, "the source text is empty")
	case len(source) > MaxSource:
		return kernel.Fail(kernel.Invalid, "the source text is larger than %d KiB", MaxSource>>10)
	case !utf8.ValidString(source) || strings.ContainsRune(source, 0):
		return kernel.Fail(kernel.Invalid, "the source is not a text in UTF-8")
	}
	return nil
}

func (s *Service) run(ctx context.Context, t *Ticket, r Runner, j Job) (Result, error) {
	start := s.now()
	res, err := r.Check(ctx, j)
	if err == nil {
		s.learn(j.Exercise.Language, s.now().Sub(start))
	}
	if ctx.Err() != nil {
		return Result{}, context.Cause(ctx)
	}
	if refusal := (*kernel.Error)(nil); err != nil && !errors.As(err, &refusal) {
		s.lose(t)
		return Result{}, errLost
	}
	return res, err
}

func (s *Service) nonce() string {
	if s.Nonce == nil {
		return "0"
	}
	return s.Nonce()
}

// problem runs the learner's function in the harness of its language.
func (s *Service) problem(ctx context.Context, t *Ticket, r Runner, e Exercise, source string, submit bool) (Result, error) {
	var cases []int
	for i, c := range e.Problem.Cases {
		if submit || c.Example {
			cases = append(cases, i)
		}
	}
	marker := "KATALAB-" + s.nonce()
	if s.Harness == nil {
		return Result{}, kernel.Fail(kernel.Unavailable, "problems cannot be checked here")
	}
	src, files, err := s.Harness.Compose(e.Language, source, *e.Problem, cases, marker)
	if err != nil {
		return Result{}, err
	}
	job := e
	job.Files = files
	res, err := s.run(ctx, t, r, Job{Exercise: job, Source: src})
	if err != nil {
		return Result{}, err
	}
	return judge(*e.Problem, e.Language, cases, res, marker, submit), nil
}

// Waiting is the length of the line, for the log.
func (s *Service) Waiting() int {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.line.Waiting()
}

// startTime is what a run takes as long as nothing is known about it.
const startTime = 2 * time.Second

// learn moves the usual time of a language a little towards the latest one.
func (s *Service) learn(language string, took time.Duration) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if usual, ok := s.usual[language]; ok {
		took = usual + (took-usual)/10
	}
	s.usual[language] = took
}

func (s *Service) enter(who Who, language string, end context.CancelCauseFunc) (*Ticket, chan struct{}, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	takes, ok := s.usual[language]
	if !ok {
		takes = startTime
	}
	t, replaced, err := s.line.Enter(who, takes, s.now())
	if err != nil {
		return nil, nil, err
	}
	if replaced != nil {
		s.entries[replaced].end(errReplaced)
	}
	changed := make(chan struct{}, 1)
	s.entries[t] = entry{changed, end}
	s.advance()
	return t, changed, nil
}

func (s *Service) leave(t *Ticket) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.line.Leave(t)
	delete(s.entries, t)
	s.advance()
}

// lose takes the runner of t out of service until it answers again.
func (s *Service) lose(t *Ticket) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if t.Running() {
		s.line.SetRunner(t.runner, false, 0)
	}
	s.advance()
}

// advance fills free places and wakes everybody to look again.
func (s *Service) advance() {
	s.line.Next(s.now())
	for _, e := range s.entries {
		select {
		case e.changed <- struct{}{}:
		default:
		}
	}
}

func (s *Service) look(t *Ticket) (o Outlook, r Runner, ready bool) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if t.Running() {
		return Outlook{}, s.runners[t.runner], true
	}
	o = s.line.Forecast(s.now())[t]
	o.In = o.In.Round(time.Second)
	return o, nil, s.line.Ready()
}

// Languages returns the languages some runner that is ready checks.
func (s *Service) Languages(ctx context.Context) []string {
	s.askRunners(ctx)
	s.mu.Lock()
	defer s.mu.Unlock()
	var all []string
	for _, list := range s.languages {
		for _, l := range list {
			if !slices.Contains(all, l) {
				all = append(all, l)
			}
		}
	}
	slices.Sort(all)
	return all
}

// askRunners asks every runner how it is, unless that was just done.
func (s *Service) askRunners(ctx context.Context) {
	s.mu.Lock()
	fresh := s.line.Ready() && s.now().Sub(s.asked) < statusAge
	s.mu.Unlock()
	if fresh {
		return
	}
	// The answer is for everybody, also if this caller leaves.
	ctx = context.WithoutCancel(ctx)
	var wg sync.WaitGroup
	for i, r := range s.runners {
		wg.Go(func() {
			st, err := r.Status(ctx)
			s.mu.Lock()
			defer s.mu.Unlock()
			s.line.SetRunner(i, err == nil && st.Ready, st.Capacity)
			if s.languages == nil {
				s.languages = map[int][]string{}
			}
			s.languages[i] = nil
			if err == nil && st.Ready {
				s.languages[i] = st.Languages
				if len(st.Languages) == 0 {
					s.languages[i] = []string{"rust", "c"}
				}
			}
			s.advance()
		})
	}
	wg.Wait()
	s.mu.Lock()
	s.asked = s.now()
	s.mu.Unlock()
}

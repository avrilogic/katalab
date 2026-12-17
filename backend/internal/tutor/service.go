package tutor

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"sync"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Service holds the use cases.
type Service struct {
	Store     Store
	Catalogue Catalogue
	Models    Answerer
	// Checker may be nil: changes are shown without a run.
	Checker Checker
	// Sealer is nil without KATALAB_SECRET_KEY; then there is no tutor.
	Sealer Sealer
	// Allowed are the addresses providers may have.
	Allowed []string
	// Alarm may be nil: no mails.
	Alarm Alarm
	// Counted may be nil. It is told of every question that was paid for,
	// for the concept map; never of its text.
	Counted func(ctx context.Context, actor kernel.Actor, exercise string)
	// Reviewed may be nil. It is told of a review of a design task that found
	// every must-have covered.
	Reviewed func(ctx context.Context, actor kernel.Actor, exercise string) error
	// Coach may be nil; then nothing is offered on For You. It returns the
	// learner's progress as text: concept map, what matters, today's list.
	Coach func(ctx context.Context, actor kernel.Actor) (string, error)
	Now   kernel.Clock
	NewID kernel.IDs

	mu sync.Mutex
	// asking are the accounts that are being answered.
	asking map[uuid.UUID]bool
	// addresses counts the questions of each network address on day.
	day       time.Time
	addresses map[string]int
	cleaned   time.Time
}

// ForYou is the exercise id of questions on the For You page.
const ForYou = "for-you"

var (
	errNone    = kernel.Fail(kernel.Precondition, "there is no tutor here; the operator has to set KATALAB_SECRET_KEY")
	errNoModel = kernel.Fail(kernel.Unavailable, "the tutor does not answer at the moment; please try again later")
)

// Available reports whether members can ask anything.
func (s *Service) Available(ctx context.Context) (bool, error) {
	if s.Sealer == nil {
		return false, nil
	}
	set, err := s.Store.Set(ctx)
	return len(set.Offers(kernel.Actor{})) > 0, err
}

// Desk is what the page of an exercise needs.
type Desk struct {
	Offers []Function
	// AskFor are the recipients the actor has not agreed to yet.
	AskFor   []Provider
	Messages []Message
}

// Open returns what the actor can ask, and the conversation.
func (s *Service) Open(ctx context.Context, actor kernel.Actor, exercise string) (Desk, error) {
	if s.Sealer == nil {
		return Desk{}, nil
	}
	set, err := s.Store.Set(ctx)
	if err != nil {
		return Desk{}, err
	}
	d := Desk{Offers: set.Offers(actor)}
	if len(d.Offers) == 0 {
		return d, nil
	}
	agreed, err := s.Store.Agreed(ctx, actor)
	if err != nil {
		return Desk{}, err
	}
	d.AskFor = without(set.recipients(d.Offers), agreed)
	d.Messages, err = s.Store.Messages(ctx, actor, exercise)
	return d, err
}

// Agree notes that the actor's questions may go to these providers.
func (s *Service) Agree(ctx context.Context, actor kernel.Actor, providers []uuid.UUID) error {
	return s.Store.Agree(ctx, actor, providers, s.Now())
}

// Clear deletes the actor's conversation about an exercise, or all.
func (s *Service) Clear(ctx context.Context, actor kernel.Actor, exercise string) error {
	return s.Store.Clear(ctx, actor, exercise)
}

// Report shows an answer of the actor to the admins.
func (s *Service) Report(ctx context.Context, actor kernel.Actor, id uuid.UUID) error {
	return s.Store.Report(ctx, actor, id)
}

// enter lets one question of each person through at a time, and as many of an
// address as a day allows.
func (s *Service) enter(actor kernel.Actor, address string, most int) (leave func(), err error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.asking[actor.ID] {
		return nil, kernel.Fail(kernel.Exhausted, "the tutor is still answering your last question")
	}
	now := s.Now()
	if today := startOfDay(now); s.addresses == nil || !s.day.Equal(today) {
		s.day, s.addresses = today, map[string]int{}
	}
	if s.addresses[address] >= most {
		return nil, kernel.Fail(kernel.Exhausted, "the limit is %d questions a day from one network; it goes on in %s", most, untilTomorrow(now))
	}
	s.addresses[address]++
	if s.asking == nil {
		s.asking = map[uuid.UUID]bool{}
	}
	s.asking[actor.ID] = true
	return func() {
		s.mu.Lock()
		defer s.mu.Unlock()
		delete(s.asking, actor.ID)
	}, nil
}

// Events of an answer; an error of theirs ends it.
type Events struct {
	// Asked gets the question as it was kept.
	Asked func(Message) error
	Words func(string) error
	// Checking comes before the run of a change.
	Checking func() error
}

// Ask answers a question. address is the caller's network address. If ctx
// ends on the way, what there is of the answer is kept.
func (s *Service) Ask(ctx context.Context, actor kernel.Actor, address, exercise, function string, q Question, ev Events) (Message, error) {
	if s.Sealer == nil {
		return Message{}, errNone
	}
	e, ok := s.Catalogue.Exercise(exercise)
	if exercise == ForYou {
		e, ok = Exercise{ID: ForYou, Name: "For You"}, s.Coach != nil && !actor.Guest
	}
	if !ok {
		return Message{}, kernel.Fail(kernel.NotFound, "there is no exercise %q", exercise)
	}
	set, err := s.Store.Set(ctx)
	if err != nil {
		return Message{}, err
	}
	offers := set.Offers(actor)
	i := slices.IndexFunc(offers, func(f Function) bool { return f.ID == function })
	if i < 0 {
		return Message{}, kernel.Fail(kernel.Precondition, "the tutor does not offer this at the moment; please reload the page")
	}
	f := offers[i]
	if (exercise == ForYou) != (f.Place == AtForYou) {
		return Message{}, kernel.Fail(kernel.Invalid, "this function belongs to another page")
	}
	switch {
	case e.Design != nil && f.Place != AtReview && f.Place != AtQuestion:
		return Message{}, kernel.Fail(kernel.Invalid, "this function belongs to exercises with code")
	case e.Design == nil && f.Place == AtReview:
		return Message{}, kernel.Fail(kernel.Invalid, "this function belongs to design tasks")
	}
	if exercise == ForYou {
		if e.Description, err = s.Coach(ctx, actor); err != nil {
			return Message{}, err
		}
	}
	if err := q.check(f); err != nil {
		return Message{}, err
	}
	agreed, err := s.Store.Agreed(ctx, actor)
	if err != nil {
		return Message{}, err
	}
	if len(without(set.recipients([]Function{f}), agreed)) > 0 {
		return Message{}, kernel.Fail(kernel.Precondition, "please agree first to where your question goes")
	}
	leave, err := s.enter(actor, address, set.Settings.PerAddressDay)
	if err != nil {
		return Message{}, err
	}
	defer leave()
	s.forget(ctx)

	before, err := s.Store.Messages(ctx, actor, exercise)
	if err != nil {
		return Message{}, err
	}
	var saved []Offered
	if f.MayDraw && e.Design == nil {
		published, err := s.Store.Pictures(ctx, true)
		if err != nil {
			return Message{}, err
		}
		saved = offered(published, e)
	}
	call := Call{MaxOutput: f.MaxOutput, System: system(f, e, saved), Turns: turns(before, f, q, e.Design)}
	weight := 1
	if e.Design != nil {
		call.System = designSystem(f, e)
		if f.Place == AtReview {
			weight = set.Settings.ReviewWeight
		}
	}
	m, err := s.answer(ctx, actor, address, exercise, f, set.choices(f), call, q, saved, e.Design, weight, ev)
	// A review that finds every must-have covered completes the task (story 4.2).
	if r := m.Parts.Review; err == nil && r != nil && r.Done && s.Reviewed != nil {
		if err := s.Reviewed(context.WithoutCancel(ctx), actor, exercise); err != nil {
			return m, err
		}
	}
	return m, err
}

// CanReview reports whether the actor can have a design reviewed now: the
// tutor offers a review, and neither a limit nor a block stands in the way.
// Otherwise a learner's own tick completes a task (spec 010, story 4.5).
func (s *Service) CanReview(ctx context.Context, actor kernel.Actor) (bool, error) {
	if s.Sealer == nil || actor.Guest {
		return false, nil
	}
	set, err := s.Store.Set(ctx)
	if err != nil || !slices.ContainsFunc(set.Offers(actor), func(f Function) bool { return f.Place == AtReview }) {
		return false, err
	}
	now := s.Now()
	b, err := s.Store.Spent(ctx, actor, since(now))
	if err != nil {
		return false, err
	}
	return set.Settings.Allow(Usage{At: now, Weight: set.Settings.ReviewWeight}, b) == nil, nil
}

// answer asks one model after the other until one speaks.
func (s *Service) answer(ctx context.Context, actor kernel.Actor, address, exercise string, f Function, models []Choice, call Call, q Question, saved []Offered, d *Design, weight int, ev Events) (Message, error) {
	var said strings.Builder
	asked := false
	// The question is kept only once it is paid for: a refused one leaves no
	// trace.
	paid := func() error {
		if asked {
			return nil
		}
		asked = true
		m := Message{ID: s.NewID(), ExerciseID: exercise, Text: q.shown(f), CreatedAt: s.Now()}
		if err := s.Store.AddMessage(ctx, actor, m); err != nil {
			return err
		}
		if s.Counted != nil {
			s.Counted(context.WithoutCancel(ctx), actor, exercise)
		}
		return ev.Asked(m)
	}
	words := func(w string) error {
		said.WriteString(w)
		return ev.Words(w)
	}
	var err error
	for n, c := range models {
		_, err = s.pay(ctx, actor, Usage{Function: f.Name, Again: n > 0, Weight: weight}, c, call, paid, words)
		// Words that are out cannot be taken back, so nobody else goes on.
		if err == nil || ctx.Err() != nil || said.Len() > 0 || refused(err) {
			break
		}
	}
	if strings.TrimSpace(said.String()) == "" {
		switch {
		case ctx.Err() != nil:
			return Message{}, context.Cause(ctx)
		case refused(err):
			return Message{}, err
		}
		return Message{}, errors.Join(errNoModel, err)
	}
	m := Message{ID: s.NewID(), ExerciseID: exercise, Answer: true, Incomplete: err != nil, CreatedAt: s.Now()}
	var used []Offered
	m.Text, m.Parts, used = parse(clean(said.String()), q.Source, f, saved, d)
	for _, o := range used {
		if o.Saved != uuid.Nil() {
			_ = s.Store.Shown(context.WithoutCancel(ctx), o.Saved) // only a number for the admins
		}
	}
	if c := m.Parts.Change; c != nil && s.Checker != nil && ctx.Err() == nil && ev.Checking() == nil {
		c.Check = s.check(ctx, actor, address, exercise, c.apply(strings.Split(q.Source, "\n")))
	}
	// Also if the page was closed in the meantime.
	return m, s.Store.AddMessage(context.WithoutCancel(ctx), actor, m)
}

// check runs the code with a change. Without a result, for example because
// every place is taken, the page says that it was not run.
func (s *Service) check(ctx context.Context, actor kernel.Actor, address, exercise, source string) Check {
	ctx, cancel := context.WithTimeout(ctx, checkTime)
	defer cancel()
	switch ok, err := s.Checker.Passes(ctx, actor, address, exercise, source); {
	case err != nil:
		return ""
	case ok:
		return Passed
	}
	return Failed
}

// checkTime is how long the learner waits for the run of a change.
const checkTime = 30 * time.Second

// clean makes text of a model fit for the database.
func clean(s string) string {
	return strings.ReplaceAll(strings.ToValidUTF8(s, ""), "\x00", "")
}

// refused tells a refusal for the caller from a provider that does not work.
func refused(err error) bool {
	var e *kernel.Error
	return errors.As(err, &e) && e.Kind != kernel.Unavailable
}

// pay sets the highest cost aside, asks the model, books the real cost and
// returns it.
func (s *Service) pay(ctx context.Context, actor kernel.Actor, u Usage, c Choice, call Call, paid func() error, words func(string) error) (int64, error) {
	// The operator may have taken the address off the list since.
	if !slices.Contains(s.Allowed, c.Provider.URL) {
		return 0, fmt.Errorf("the address of %q is not allowed any more", c.Provider.Name)
	}
	if len(c.Provider.SealedKey) > 0 {
		key, err := s.Sealer.Open(c.Provider.ID.String(), c.Provider.SealedKey)
		if err != nil {
			return 0, err
		}
		call.Key = key
	}
	call.Kind, call.URL, call.Model, call.Effort = c.Provider.Kind, c.Provider.URL, c.Model.Name, c.Model.Effort

	now := s.Now()
	u.ID, u.Model, u.At = s.NewID(), c.Model.Name, now
	u.Cost = c.Model.Price.Most(call.size(), call.MaxOutput)
	if err := s.Store.Reserve(ctx, actor, u, since(now), func(set Settings, b Spent) error { return set.Allow(u, b) }); err != nil {
		return 0, err
	}
	started := false
	var used Tokens
	known := false
	err := paid()
	if err == nil {
		used, known, err = s.Models.Answer(ctx, call, func(w string) error {
			started = true
			return words(w)
		})
	}
	// Without a word from the provider the highest cost stays booked, unless
	// it has refused the question; so the books never say too little.
	cost := u.Cost
	switch {
	case known:
		cost = max(0, c.Model.Price.Cost(used))
	case err != nil && !started && ctx.Err() == nil:
		cost = 0
	}
	after := context.WithoutCancel(ctx)
	month, serr := s.Store.Settle(after, u.ID, cost, startOfMonth(now))
	if serr == nil {
		serr = s.warn(after, month, now)
	}
	return cost, errors.Join(err, serr)
}

// warn tells the admins once a month that the budget goes to its end.
func (s *Service) warn(ctx context.Context, month int64, now time.Time) error {
	if s.Alarm == nil {
		return nil
	}
	set, err := s.Store.Set(ctx)
	if err != nil || !set.Settings.Warn(month, now) {
		return err
	}
	first, err := s.Store.Warned(ctx, monthName(now))
	if err != nil || !first {
		return err
	}
	// A mail that cannot be sent must not spoil the answer.
	_ = s.Alarm(ctx, "The tutor has used 80 % of its budget",
		"The tutor of KataLab has used 80 % of this month's budget.\n\n"+
			"When it is used up, the tutor stops until the 1st. You can change the budget or switch the tutor off in KataLab on the page \"Tutor\".\n")
	return nil
}

// forget cleans up, once an hour at most.
func (s *Service) forget(ctx context.Context) {
	now := s.Now()
	s.mu.Lock()
	due := now.Sub(s.cleaned) >= time.Hour
	if due {
		s.cleaned = now
	}
	s.mu.Unlock()
	if due {
		_ = s.Store.Forget(ctx, now.Add(-Keep)) // the next hour tries again
	}
}

// Package tutor answers questions about an exercise with a language model:
// what can be asked, what a model is told, what it may cost. What a model
// says is the text of a stranger; nothing here acts on it.
package tutor

import (
	"slices"
	"strings"
	"time"
	"unicode/utf8"
	"uuid"

	"katalab/internal/kernel"
)

// Keep is how long conversations stay after their last message, and how long
// the usage knows its person.
const Keep = 30 * 24 * time.Hour

// Place is where a function shows up.
type Place string

// The places.
const (
	AtError     Place = "error"
	AtSelection Place = "selection"
	AtExercise  Place = "exercise"
	AtQuestion  Place = "question"
	AtSolved    Place = "solved"
	// AtForYou is on the For You page (spec 008): instead of an exercise the
	// model gets the learner's concept map, what matters to them and today's
	// list.
	AtForYou Place = "for_you"
	// AtReview reviews the design of a design task against its rubric (spec
	// 010); its answer carries one entry per rubric point.
	AtReview Place = "design_review"
)

// Kind is the language a provider speaks.
type Kind string

// The kinds.
const (
	Anthropic Kind = "anthropic"
	OpenAI    Kind = "openai"
)

// Provider runs models.
type Provider struct {
	ID   uuid.UUID
	Name string
	Kind Kind
	// URL is without a slash at the end.
	URL string
	// SealedKey is empty for a server that needs none.
	SealedKey []byte
	Enabled   bool
}

// Model of a provider.
type Model struct {
	ID, ProviderID uuid.UUID
	// Name is what the provider calls it.
	Name  string
	Price Price
	// Effort is how much it thinks; empty for the provider's default.
	Effort  string
	Enabled bool
}

// Function is one thing the tutor does.
type Function struct {
	ID, Name     string
	Place        Place
	Instructions string
	// Former instructions, the newest first.
	Former []string
	// Model answers, Second if that fails; the zero id is none.
	Model, Second uuid.UUID
	// MaxOutput in tokens, thinking included.
	MaxOutput  int
	AdminsOnly bool
	Enabled    bool
	// MayChange: it may offer a change of the code. MayDraw: it may add
	// pictures.
	MayChange, MayDraw bool
}

// Message of a conversation.
type Message struct {
	ID         uuid.UUID
	ExerciseID string
	Text       string
	Answer     bool
	Incomplete bool
	Reported   bool
	CreatedAt  time.Time
	Parts      Parts
}

// Report is an answer a learner has shown to the admins.
type Report struct {
	Message
	Question string
}

// Set is everything an admin has set up.
type Set struct {
	Settings  Settings
	Providers []Provider
	Models    []Model
	// Functions that were saved. AllFunctions has the others as well.
	Functions []Function
}

// BuiltIn are the functions that come with KataLab, with their original
// instructions.
func BuiltIn() []Function {
	return []Function{
		{ID: "explain-error", Name: "Explain this error", Place: AtError, MaxOutput: 3000, Enabled: true, MayDraw: true, Instructions: `The learner's last run failed. Explain the first error that matters: what the compiler, the test or the program complains about, and why this code causes it. Point at the lines. Say in general terms what kind of change is needed and end with one question or one hint that lets the learner find the change. Do not write the corrected code.`},
		{ID: "explain-selection", Name: "Explain", Place: AtSelection, MaxOutput: 2500, Enabled: true, MayDraw: true, Instructions: `Explain the selected lines: what they do, and the one idea of the language that is needed to read them. If they contain the mistake of this exercise, say that it is worth a second look, not what it is.`},
		{ID: "next-step", Name: "Show me the next step", Place: AtExercise, MaxOutput: 2000, Enabled: true, MayDraw: true, Instructions: `The learner does not know how to go on. Give the smallest next step that moves them forward, in two or three sentences, and the line where it belongs. If something already works, say so first, in a few words and only if it is true. Do not write the solution.`},
		{ID: "change", Name: "Show me the change", Place: AtExercise, MaxOutput: 4000, Enabled: true, MayChange: true, Instructions: `The learner has tried and now wants to see how it is done. Show the change that makes this exercise work, and name the one idea of the language behind it, so that they can do the next one alone.`},
		{ID: "review", Name: "What was good?", Place: AtSolved, MaxOutput: 1500, Enabled: true, Instructions: `The learner has just solved this exercise. Look at their code in code_now. Say in one or two sentences what is good about this solution; be concrete and true, no flattery. Then name one thing worth a look next: a shorter way, a habit of people who write this language every day, or the question that follows from this idea. Here you may show a few lines of code. At most 90 words.`},
		{ID: "coach", Name: "What should I work on?", Place: AtForYou, MaxOutput: 2000, Enabled: true, Instructions: `This question comes from the For You page, not from an exercise. Instead of an exercise you get the learner's progress: the concept map with levels and their reasons, what matters to them, and today's list with why each entry is on it. Answer their question from this, for example what to work on next or why something is on the list. Name the weak concepts that matter to them and lead to entries of today's list. You may link to KataLab with Markdown links, and only to the addresses in the progress: exercises as [name](/course/exercise), concepts as [name](/concepts/id), explainers as [question](/explained/id). Never invent a level, an exercise or an address. You cannot change the list or the map; if they want that, tell them about "Not now", "Too easy" and the sliders on the account page. At most 150 words.`},
		{ID: "design-review", Name: "Review my design", Place: AtReview, MaxOutput: 4000, Enabled: true, Instructions: `The learner has submitted their design for review. Go through the rubric point by point and judge what design_now really contains, not what it could mean. Be concrete: name the boxes, the numbers or the sentences you mean. Where a point is missing or partly there, say what is missing as a hint or a question, not as the finished answer.`},
		{ID: "question", Name: "Ask", Place: AtQuestion, MaxOutput: 3000, Enabled: true, MayDraw: true, Instructions: `Answer the learner's question about this exercise or its language. Examples may be short pieces of code that show the idea with other names than the exercise. If they ask for the solution, offer the next step instead.`},
	}
}

// AllFunctions returns those that come with KataLab, as saved or else as they
// came, and then the admins' own.
func (s Set) AllFunctions() []Function {
	var list []Function
	saved := slices.Clone(s.Functions)
	for _, f := range BuiltIn() {
		if i := slices.IndexFunc(saved, func(g Function) bool { return g.ID == f.ID }); i >= 0 {
			f = saved[i]
			saved = slices.Delete(saved, i, i+1)
		}
		list = append(list, f)
	}
	return append(list, saved...)
}

// Original returns the instructions a function came with; empty for one of
// the admins' own.
func Original(id string) string {
	for _, f := range BuiltIn() {
		if f.ID == id {
			return f.Instructions
		}
	}
	return ""
}

// Choice is a model together with its provider.
type Choice struct {
	Model    Model
	Provider Provider
}

// choice finds a model that can answer.
func (s Set) choice(id uuid.UUID) (Choice, bool) {
	for _, m := range s.Models {
		if m.ID != id || !m.Enabled {
			continue
		}
		for _, p := range s.Providers {
			if p.ID == m.ProviderID && p.Enabled {
				return Choice{m, p}, true
			}
		}
	}
	return Choice{}, false
}

// choices of a function, the first one first.
func (s Set) choices(f Function) []Choice {
	var list []Choice
	for _, id := range []uuid.UUID{f.Model, f.Second} {
		if c, ok := s.choice(id); ok {
			list = append(list, c)
		}
	}
	return list
}

// Offers are the functions the actor can use now.
func (s Set) Offers(actor kernel.Actor) []Function {
	if !s.Settings.Enabled {
		return nil
	}
	var list []Function
	for _, f := range s.AllFunctions() {
		if f.Enabled && (!f.AdminsOnly || actor.Admin) && len(s.choices(f)) > 0 {
			list = append(list, f)
		}
	}
	return list
}

// recipients are the providers that questions to these functions may go to.
func (s Set) recipients(list []Function) []Provider {
	var all []Provider
	for _, f := range list {
		for _, c := range s.choices(f) {
			if !slices.ContainsFunc(all, func(p Provider) bool { return p.ID == c.Provider.ID }) {
				all = append(all, c.Provider)
			}
		}
	}
	return all
}

func without(list []Provider, agreed []uuid.UUID) []Provider {
	return slices.DeleteFunc(list, func(p Provider) bool { return slices.Contains(agreed, p.ID) })
}

func text(what, s string, most int) (string, error) {
	s = strings.TrimSpace(s)
	switch {
	case s == "":
		return "", kernel.Fail(kernel.Invalid, "%s is missing", what)
	case !valid(s):
		return "", kernel.Fail(kernel.Invalid, "%s is not valid text", what)
	case utf8.RuneCountInString(s) > most:
		return "", kernel.Fail(kernel.Invalid, "%s may have %d characters at most", what, most)
	}
	return s, nil
}

// valid reports whether the database takes it.
func valid(s string) bool { return utf8.ValidString(s) && !strings.ContainsRune(s, 0) }

// Check cleans a provider; allowed are the addresses of the operator.
func (p *Provider) Check(allowed []string) (err error) {
	if p.Name, err = text("the name", p.Name, 80); err != nil {
		return err
	}
	if p.Kind != Anthropic && p.Kind != OpenAI {
		return kernel.Fail(kernel.Invalid, "choose what kind of provider this is")
	}
	p.URL = strings.TrimRight(strings.TrimSpace(p.URL), "/")
	if !slices.Contains(allowed, p.URL) {
		return kernel.Fail(kernel.Invalid, "the address %q is not in KATALAB_TUTOR_URLS", p.URL)
	}
	return nil
}

// Check cleans a model.
func (m *Model) Check() (err error) {
	if m.Name, err = text("the name of the model", m.Name, 120); err != nil {
		return err
	}
	for _, p := range []int64{m.Price.Input, m.Price.Cached, m.Price.Output} {
		if p < 0 || p > 1000*Dollar {
			return kernel.Fail(kernel.Invalid, "a price is between 0 and 1,000 dollars for a million tokens")
		}
	}
	if !slices.Contains([]string{"", "low", "medium", "high"}, m.Effort) {
		return kernel.Fail(kernel.Invalid, "there is no effort %q", m.Effort)
	}
	return nil
}

// formerKept is how many former instructions a function remembers.
const formerKept = 10

// Change cleans f, which replaces before, and keeps the former instructions.
func (f *Function) Change(before Function, known Set) (err error) {
	if f.Name, err = text("the name", f.Name, 40); err != nil {
		return err
	}
	if f.Instructions, err = text("the instruction", f.Instructions, maxInstructions); err != nil {
		return err
	}
	if !slices.Contains([]Place{AtError, AtSelection, AtExercise, AtQuestion, AtSolved, AtForYou, AtReview}, f.Place) {
		return kernel.Fail(kernel.Invalid, "choose where the function shows up")
	}
	if err := checkLength(f.MaxOutput); err != nil {
		return err
	}
	if f.Model == uuid.Nil() && f.Second != uuid.Nil() {
		return kernel.Fail(kernel.Invalid, "a second model needs a first one")
	}
	for _, id := range []uuid.UUID{f.Model, f.Second} {
		if id != uuid.Nil() && !slices.ContainsFunc(known.Models, func(m Model) bool { return m.ID == id }) {
			return kernel.Fail(kernel.Invalid, "there is no such model")
		}
	}
	f.Former = slices.Clone(before.Former)
	if before.Instructions != "" && before.Instructions != f.Instructions {
		f.Former = slices.DeleteFunc(f.Former, func(s string) bool { return s == before.Instructions || s == f.Instructions })
		f.Former = slices.Insert(f.Former, 0, before.Instructions)
		f.Former = f.Former[:min(len(f.Former), formerKept)]
	}
	return nil
}

func checkLength(maxOutput int) error {
	if maxOutput < 100 || maxOutput > 16000 {
		return kernel.Fail(kernel.Invalid, "the longest answer is between 100 and 16,000 tokens")
	}
	return nil
}

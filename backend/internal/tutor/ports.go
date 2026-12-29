package tutor

import (
	"context"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Store keeps what the tutor needs. Every method is one transaction. Those
// with an actor see only what belongs to the actor.
type Store interface {
	// Set returns everything an admin has set up.
	Set(ctx context.Context) (Set, error)

	// Agreed returns the providers the actor has agreed to. Agree ignores
	// those that do not exist.
	Agreed(ctx context.Context, actor kernel.Actor) ([]uuid.UUID, error)
	Agree(ctx context.Context, actor kernel.Actor, providers []uuid.UUID, now time.Time) error

	// Messages returns a conversation, the oldest first.
	Messages(ctx context.Context, actor kernel.Actor, exercise string) ([]Message, error)
	AddMessage(ctx context.Context, actor kernel.Actor, m Message) error
	// Message returns one answer of the actor; kernel.NotFound if there is none.
	Message(ctx context.Context, actor kernel.Actor, id uuid.UUID) (Message, error)
	// Clear deletes a conversation, with an empty exercise all of them.
	Clear(ctx context.Context, actor kernel.Actor, exercise string) error
	// Report marks an answer; kernel.NotFound if there is none.
	Report(ctx context.Context, actor kernel.Actor, id uuid.UUID) error

	// Pictures returns the catalogue: all of it, those that wait first, or the
	// published ones only.
	Pictures(ctx context.Context, publishedOnly bool) ([]SavedPicture, error)
	// AddPicture adds one, unless there is one from this place of this answer
	// already.
	AddPicture(ctx context.Context, p SavedPicture, message uuid.UUID, position int) error
	// SavePicture replaces all but where and when it was made;
	// kernel.NotFound if there is none.
	SavePicture(ctx context.Context, p SavedPicture) error
	DeletePicture(ctx context.Context, id uuid.UUID) error
	// Shown counts that a picture was in an answer.
	Shown(ctx context.Context, id uuid.UUID) error

	// Reserve enters u if allow lets it. No other Reserve happens between the
	// look into the books and the entry.
	Reserve(ctx context.Context, actor kernel.Actor, u Usage, from Since, allow func(Settings, Spent) error) error
	// Spent returns what the books say of the actor, as Reserve sees it.
	Spent(ctx context.Context, actor kernel.Actor, from Since) (Spent, error)
	// Settle replaces the cost of an entry and returns the cost since month.
	Settle(ctx context.Context, id uuid.UUID, cost int64, month time.Time) (int64, error)
	// Warned notes the month of the warning; false if it was noted already.
	Warned(ctx context.Context, month string) (bool, error)
	// Forget deletes conversations without a message since then, and takes
	// the person out of older usage.
	Forget(ctx context.Context, before time.Time) error

	SaveSettings(ctx context.Context, s Settings) error
	// SaveProvider adds or replaces one. If moved, every agreement to it ends.
	SaveProvider(ctx context.Context, p Provider, moved bool) error
	// DeleteProvider and DeleteModel refuse what is in use, with
	// kernel.Precondition.
	DeleteProvider(ctx context.Context, id uuid.UUID) error
	SaveModel(ctx context.Context, m Model) error
	DeleteModel(ctx context.Context, id uuid.UUID) error
	SaveFunction(ctx context.Context, f Function) error
	DeleteFunction(ctx context.Context, id string) error
	Block(ctx context.Context, account uuid.UUID, blocked bool) error
	Dismiss(ctx context.Context, message uuid.UUID) error
	// Books sums up the usage since from.
	Books(ctx context.Context, from time.Time, s Since) (Books, error)
}

// Sum of some answers.
type Sum struct {
	Name    string
	Cost    int64
	Answers int
}

// AccountSum of one person.
type AccountSum struct {
	ID      uuid.UUID
	Email   string
	Cost    int64
	Answers int
	Blocked bool
}

// Books is what the administration shows of the usage.
type Books struct {
	Today, Month            int64
	Days, Functions, Models []Sum
	Accounts                []AccountSum
	Reports                 []Report
}

// Exercise is what a model learns about one. The solution is left out on
// purpose, also the example design of a task.
type Exercise struct {
	ID, Name, Language, Description, Hint, Intro, Source string
	// Design is set for a design task of the system design course (spec 010).
	Design *Design
}

// Catalogue knows the exercises.
type Catalogue interface {
	Exercise(id string) (Exercise, bool)
}

// Turn is one part of a conversation as a model reads it.
type Turn struct {
	Answer bool
	Text   string
}

// Call is one question to a model.
type Call struct {
	Kind      Kind
	URL, Key  string
	Model     string
	Effort    string
	MaxOutput int
	// System is the same for every question to a function about an exercise.
	System string
	// Turns end with the question.
	Turns []Turn
}

// Answerer asks models.
type Answerer interface {
	// Answer hands over the words as they come and returns what the answer
	// has used. known is false if the provider has not said so, because the
	// answer ended before its end. An error of words, or the end of ctx, ends
	// the answer and is returned.
	Answer(ctx context.Context, c Call, words func(string) error) (used Tokens, known bool, err error)
}

// Checker runs code in the sandboxes.
type Checker interface {
	// Passes reports whether the exercise passes with this source. It solves
	// nothing, and it takes no run of the actor away.
	Passes(ctx context.Context, actor kernel.Actor, address, exercise, source string) (bool, error)
}

// Sealer keeps keys unreadable in the database. The name binds a sealed key
// to its provider.
type Sealer interface {
	Seal(name, secret string) []byte
	Open(name string, sealed []byte) (string, error)
}

// News hears of what the admins should know. It does not fail: an answer must not be
// spoiled by it.
type News interface {
	// BudgetLow: 80 % of what this month has are used.
	BudgetLow(ctx context.Context)
}

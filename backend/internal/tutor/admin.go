package tutor

import (
	"context"
	"slices"
	"strings"
	"uuid"

	"katalab/internal/kernel"
)

// admin refuses everybody else, and everybody if there is no secret key.
func (s *Service) admin(actor kernel.Actor) error {
	if !actor.Admin {
		return kernel.Fail(kernel.Forbidden, "only an admin can do this")
	}
	if s.Sealer == nil {
		return errNone
	}
	return nil
}

// Administration returns what is set up and what it has cost in 30 days.
func (s *Service) Administration(ctx context.Context, actor kernel.Actor) (Set, Books, []SavedPicture, error) {
	if err := s.admin(actor); err != nil {
		return Set{}, Books{}, nil, err
	}
	set, err := s.Store.Set(ctx)
	if err != nil {
		return Set{}, Books{}, nil, err
	}
	pictures, err := s.Store.Pictures(ctx, false)
	if err != nil {
		return Set{}, Books{}, nil, err
	}
	now := s.Now()
	books, err := s.Store.Books(ctx, startOfDay(now).AddDate(0, 0, -29), since(now))
	return set, books, pictures, err
}

// SaveSettings replaces limits, budgets and the switch.
func (s *Service) SaveSettings(ctx context.Context, actor kernel.Actor, v Settings) error {
	if err := s.admin(actor); err != nil {
		return err
	}
	if err := v.Check(); err != nil {
		return err
	}
	return s.Store.SaveSettings(ctx, v)
}

func find[T any](list []T, is func(T) bool, what string) (T, error) {
	if i := slices.IndexFunc(list, is); i >= 0 {
		return list[i], nil
	}
	var none T
	return none, kernel.Fail(kernel.NotFound, "there is no such %s", what)
}

// SaveProvider adds a provider, or changes the one with the id. An empty key
// keeps the one there is.
func (s *Service) SaveProvider(ctx context.Context, actor kernel.Actor, p Provider, key string) (uuid.UUID, error) {
	if err := s.admin(actor); err != nil {
		return p.ID, err
	}
	if err := p.Check(s.Allowed); err != nil {
		return p.ID, err
	}
	moved := false
	if p.ID == uuid.Nil() {
		p.ID = s.NewID()
	} else {
		set, err := s.Store.Set(ctx)
		if err != nil {
			return p.ID, err
		}
		before, err := find(set.Providers, func(b Provider) bool { return b.ID == p.ID }, "provider")
		if err != nil {
			return p.ID, err
		}
		moved = before.URL != p.URL
		// A key never goes to another address without being typed again.
		if p.SealedKey = before.SealedKey; moved && len(p.SealedKey) > 0 && key == "" {
			return p.ID, kernel.Fail(kernel.Invalid, "enter the key again, because the address is another one")
		}
	}
	if key = strings.TrimSpace(key); key != "" {
		if len(key) > 1000 || strings.ContainsFunc(key, func(r rune) bool { return r <= ' ' || r > '~' }) {
			return p.ID, kernel.Fail(kernel.Invalid, "this does not look like a key")
		}
		p.SealedKey = s.Sealer.Seal(p.ID.String(), key)
	}
	return p.ID, s.Store.SaveProvider(ctx, p, moved)
}

// DeleteProvider removes a provider without models.
func (s *Service) DeleteProvider(ctx context.Context, actor kernel.Actor, id uuid.UUID) error {
	if err := s.admin(actor); err != nil {
		return err
	}
	return s.Store.DeleteProvider(ctx, id)
}

// SaveModel adds a model, or changes the one with the id.
func (s *Service) SaveModel(ctx context.Context, actor kernel.Actor, m Model) (uuid.UUID, error) {
	if err := s.admin(actor); err != nil {
		return m.ID, err
	}
	if err := m.Check(); err != nil {
		return m.ID, err
	}
	set, err := s.Store.Set(ctx)
	if err != nil {
		return m.ID, err
	}
	if _, err := find(set.Providers, func(p Provider) bool { return p.ID == m.ProviderID }, "provider"); err != nil {
		return m.ID, err
	}
	if m.ID == uuid.Nil() {
		m.ID = s.NewID()
	} else if _, err := find(set.Models, func(b Model) bool { return b.ID == m.ID }, "model"); err != nil {
		return m.ID, err
	}
	return m.ID, s.Store.SaveModel(ctx, m)
}

// DeleteModel removes a model that no function uses.
func (s *Service) DeleteModel(ctx context.Context, actor kernel.Actor, id uuid.UUID) error {
	if err := s.admin(actor); err != nil {
		return err
	}
	set, err := s.Store.Set(ctx)
	if err != nil {
		return err
	}
	for _, f := range set.Functions {
		if f.Model == id || f.Second == id {
			return kernel.Fail(kernel.Precondition, "the function %q uses this model; choose another one there first", f.Name)
		}
	}
	return s.Store.DeleteModel(ctx, id)
}

// SaveFunction adds a function, or changes the one with the id.
func (s *Service) SaveFunction(ctx context.Context, actor kernel.Actor, f Function) (string, error) {
	if err := s.admin(actor); err != nil {
		return f.ID, err
	}
	set, err := s.Store.Set(ctx)
	if err != nil {
		return f.ID, err
	}
	var before Function
	if f.ID == "" {
		if f.ID = s.NewID().String(); len(set.Functions) >= 50 {
			return "", kernel.Fail(kernel.Exhausted, "there are 50 functions already; remove one first")
		}
	} else if before, err = find(set.AllFunctions(), func(b Function) bool { return b.ID == f.ID }, "function"); err != nil {
		return f.ID, err
	}
	if Original(f.ID) != "" {
		f.Place = before.Place
	}
	if err := f.Change(before, set); err != nil {
		return f.ID, err
	}
	return f.ID, s.Store.SaveFunction(ctx, f)
}

// DeleteFunction removes one of the admins' own.
func (s *Service) DeleteFunction(ctx context.Context, actor kernel.Actor, id string) error {
	if err := s.admin(actor); err != nil {
		return err
	}
	if Original(id) != "" {
		return kernel.Fail(kernel.Precondition, "this function belongs to KataLab; switch it off instead")
	}
	return s.Store.DeleteFunction(ctx, id)
}

// Block keeps an account from asking, or lets it again.
func (s *Service) Block(ctx context.Context, actor kernel.Actor, account uuid.UUID, blocked bool) error {
	if err := s.admin(actor); err != nil {
		return err
	}
	return s.Store.Block(ctx, account, blocked)
}

// Dismiss takes an answer off the list of reports.
func (s *Service) Dismiss(ctx context.Context, actor kernel.Actor, message uuid.UUID) error {
	if err := s.admin(actor); err != nil {
		return err
	}
	return s.Store.Dismiss(ctx, message)
}

// Trial is a question of an admin with instructions that are not saved.
type Trial struct {
	Model        uuid.UUID
	Instructions string
	// Exercise may be empty: then this only tests whether the model answers.
	Exercise, Source, Question string
	MaxOutput                  int
	MayChange, MayDraw         bool
}

// Try answers a trial and returns what it has cost. The limits of persons do
// not count for it, the budget does. It works while the tutor is off.
func (s *Service) Try(ctx context.Context, actor kernel.Actor, t Trial) (Message, int64, error) {
	if err := s.admin(actor); err != nil {
		return Message{}, 0, err
	}
	set, err := s.Store.Set(ctx)
	if err != nil {
		return Message{}, 0, err
	}
	c, ok := set.choice(t.Model)
	if !ok {
		return Message{}, 0, kernel.Fail(kernel.Invalid, "this model or its provider is switched off")
	}
	// Thinking counts as well, so a short answer still needs some room.
	call := Call{MaxOutput: 1000, System: "You are tested. Answer with one short sentence.", Turns: []Turn{{Text: "Do you hear me?"}}}
	var f Function
	var saved []Offered
	var design *Design
	if t.Exercise != "" {
		e, ok := s.Catalogue.Exercise(t.Exercise)
		if !ok {
			return Message{}, 0, kernel.Fail(kernel.NotFound, "there is no exercise %q", t.Exercise)
		}
		if t.Instructions, err = text("the instruction", t.Instructions, maxInstructions); err != nil {
			return Message{}, 0, err
		}
		if err := checkLength(t.MaxOutput); err != nil {
			return Message{}, 0, err
		}
		if t.Source == "" {
			t.Source = e.Source
		}
		f = Function{Place: AtQuestion, Instructions: t.Instructions, MayChange: t.MayChange, MayDraw: t.MayDraw}
		// On a design task without a question it is tried as a review.
		if design = e.Design; design != nil {
			f.MayChange, f.MayDraw = false, false
			if strings.TrimSpace(t.Question) == "" {
				f.Place = AtReview
			}
		}
		q := Question{Text: t.Question, Source: t.Source}
		if err := q.check(f); err != nil {
			return Message{}, 0, err
		}
		if f.MayDraw {
			published, err := s.Store.Pictures(ctx, true)
			if err != nil {
				return Message{}, 0, err
			}
			saved = offered(published, e)
		}
		call = Call{MaxOutput: t.MaxOutput, System: system(f, e, saved), Turns: turns(nil, f, q, design)}
		if design != nil {
			call.System = designSystem(f, e)
		}
	}
	var said strings.Builder
	cost, err := s.pay(ctx, actor, Usage{Function: "Trial", Again: true, Trial: true}, c, call, func() error { return nil }, func(w string) error {
		said.WriteString(w)
		return nil
	})
	if err != nil && !refused(err) {
		// An admin may read why it does not work.
		return Message{}, cost, kernel.Fail(kernel.Unavailable, "the model does not answer: %s", short(err))
	}
	m := Message{Answer: true, CreatedAt: s.Now()}
	m.Text, m.Parts, _ = parse(clean(said.String()), t.Source, f, saved, design)
	return m, cost, err
}

func short(err error) string {
	s := []rune(clean(err.Error()))
	return string(s[:min(len(s), 400)])
}

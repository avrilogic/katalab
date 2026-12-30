package account

import (
	"context"
	"slices"
	"uuid"
)

// What is a thing that happens to an account.
type What int

const (
	PasswordChanged What = iota + 1
	// PasswordSet: it had none here before.
	PasswordSet
	Connected
	Disconnected
	// Opened: somebody made it themselves. This and the next are for admins.
	Opened
	// Held: accounts wait for the yes of an admin (GoneADay). It names none.
	Held
)

// Happened is what somebody should hear of, in case it was not them. What happens at
// idp is not here: idp tells it itself.
type Happened struct {
	What    What
	Account Account
	// Provider is what people call the one that is (dis)connected.
	Provider string
	// Told: a Letter has told it already.
	Told bool
}

// News takes it on. It does not fail: what happened stays so, told or not.
type News interface {
	Tell(ctx context.Context, h Happened)
}

func (s *Service) tell(ctx context.Context, h Happened) {
	if s.News != nil {
		s.News.Tell(ctx, h)
	}
}

// Reach finds an account by its id, to send its owner something: one that idp keeps has
// the address from there.
func (s *Service) Reach(ctx context.Context, id uuid.UUID) (Account, error) {
	a, err := s.Store.ByID(ctx, id)
	if err != nil {
		return Account{}, err
	}
	return s.asThere(a), nil
}

// Administrators are all admins whose account goes on; one whose owner is gone at idp
// does not.
func (s *Service) Administrators(ctx context.Context) ([]Account, error) {
	all, err := s.Store.List(ctx)
	all = slices.DeleteFunc(all, func(a Account) bool { return !a.Admin || a.ended(s.Now()) || !a.HeldAt.IsZero() })
	for i, a := range all {
		all[i] = s.asThere(a)
	}
	return all, err
}

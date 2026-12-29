package account

import (
	"context"
	"errors"
	"slices"

	"katalab/internal/kernel"
)

// An account moves to idp, or back (docu/architecture.md, "Who keeps an account").
// Its id stays, and with it everything that belongs to it.

// Moving is what idp is told about an account that it shall keep.
type Moving struct {
	Email, Name string
	// PasswordHash counts there only once the password was typed there. Empty: it
	// has none.
	PasswordHash string
	// Administrative: they are an admin here.
	Administrative bool
}

// String prints nothing of the hash.
func (Moving) String() string { return "an account that moves" }

func (a Account) mayMove() error {
	if a.KeptBy != "" {
		return kernel.Fail(kernel.Precondition, "this account is not kept here any more")
	}
	return a.passing()
}

// BeginMove starts to hand the account over. It asks for the password again: a
// stolen session must not give the account away.
func (s *Service) BeginMove(ctx context.Context, c Caller, password, client string) (address, token string, err error) {
	t, connected := s.there()
	if !connected {
		return "", "", noIdp()
	}
	if err := c.Account.mayMove(); err != nil {
		return "", "", err
	}
	if c.Account.Idp != (Subject{}) && c.Account.Idp.Issuer != t.Issuer {
		return "", "", ErrIdpConnected
	}
	if err := s.confirm(c, password, client); err != nil {
		return "", "", err
	}
	w := Way{Wish: WishMove, AccountID: c.Account.ID, SessionHash: s.Secrets.HashToken(c.Token), Next: "/account?done=moved"}
	return s.begin(ctx, w, Errand{Moving: Moving{
		Email: c.Account.Email, Name: c.Account.Name, PasswordHash: c.Account.PasswordHash, Administrative: c.Account.Admin,
	}}, client)
}

// mayTakeBack: idp was heard lately.
func (c Caller) mayTakeBack() error {
	switch {
	case c.Account.KeptBy == "":
		return kernel.Fail(kernel.Precondition, "this account is kept here already")
	case c.Silent != "" || !c.connected:
		return kernel.Fail(kernel.Unavailable, "%s does not answer; try again later", c.idp)
	}
	return nil
}

// BeginTakeBack sends them to idp, where they sign in once more and say yes.
func (s *Service) BeginTakeBack(ctx context.Context, c Caller, client string) (address, token string, err error) {
	if err := c.mayTakeBack(); err != nil {
		return "", "", err
	}
	w := Way{Wish: WishTakeBack, AccountID: c.Account.ID, SessionHash: s.Secrets.HashToken(c.Token), Next: "/account"}
	return s.begin(ctx, w, Errand{Sub: c.Account.Idp.Sub}, client)
}

// TakingBack says whose account it is, once they are back and choose a password.
func (s *Service) TakingBack(ctx context.Context, c Caller, token string) (email string, err error) {
	_, err = s.takingBack(ctx, c, token)
	return c.Account.Email, err
}

func (s *Service) takingBack(ctx context.Context, c Caller, token string) (Way, error) {
	w, err := s.Store.WayByToken(ctx, s.Secrets.HashToken(token), s.Now())
	if err != nil && !kernel.Is(err, kernel.NotFound) {
		return Way{}, err
	}
	theirs := err == nil && w.Wish == WishTakeBack && w.Person != nil && w.AccountID == c.Account.ID &&
		slices.Equal(w.SessionHash, s.Secrets.HashToken(c.Token))
	if !theirs || w.Person.Issuer != c.Account.KeptBy {
		return Way{}, kernel.Fail(kernel.NotFound, "this has expired; begin again on your account page")
	}
	return w, c.mayTakeBack()
}

// TakeBack keeps the account here again, with a password of its own. Until then idp
// keeps it, so there is always one way in, and never two.
func (s *Service) TakeBack(ctx context.Context, c Caller, token, password string) error {
	w, err := s.takingBack(ctx, c, token)
	if err != nil {
		return err
	}
	if err := checkNewPassword(password); err != nil {
		return err
	}
	ended, err := s.Store.TakeBack(ctx, c.Account, s.Secrets.HashPassword(password), w.SessionHash)
	if err != nil {
		return err
	}
	s.forget(ctx, append(ended, c.sid)...)
	s.changed()
	s.tell(ctx, Happened{What: PasswordSet, Account: c.Account})
	return s.doneWith(ctx, w)
}

// TakenBack is what the command says about one account.
type TakenBack struct {
	Email string
	// Password is its new one; empty: it was left alone, for another account here has
	// the same address.
	Password string
}

// TakeAllBack is for the day on which idp is given up, or gone: every account that
// it keeps is kept here again, with a new password, and signed out. Then KataLab
// forgets the connection, or accounts that are only connected would wait for idp for
// ever. It asks nobody.
func (s *Service) TakeAllBack(ctx context.Context) ([]TakenBack, error) {
	all, err := s.Store.List(ctx)
	if err != nil {
		return nil, err
	}
	// The older one gets the address if two have the same.
	slices.SortFunc(all, func(a, b Account) int { return a.ID.Compare(b.ID) })
	var done []TakenBack
	for _, a := range all {
		if a.KeptBy == "" {
			continue
		}
		password := s.Secrets.NewPassword()
		_, err := s.Store.TakeBack(ctx, a, s.Secrets.HashPassword(password), nil)
		if e := (*kernel.Error)(nil); errors.As(err, &e) && e.Kind == kernel.Exists {
			password = ""
		} else if err != nil {
			return done, err
		}
		done = append(done, TakenBack{Email: a.Email, Password: password})
	}
	return done, s.Store.ForgetIdp(ctx)
}

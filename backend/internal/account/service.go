package account

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	"katalab/internal/kernel"
)

// Service holds the use cases.
type Service struct {
	Store   Store
	Secrets Secrets
	Now     kernel.Clock
	NewID   kernel.IDs

	Options Options
	// Mailer, Google and Idp may be nil: not set up.
	Mailer Mailer
	// News may be nil: nobody is told.
	News   News
	Google Google
	Idp    Idp
	// Line is the connection with idp, if one is possible; then Idp is nil.
	Line     Line
	LineFrom LineFrom

	throttle                       Throttle
	mailsTo, mailsFrom, guestsFrom Quota
	// attempts are those that came back from the identity provider, begun the ways
	// to idp.
	attempts, begun Quota
	// decoy is checked for unknown e-mails, so they take as long as a wrong
	// password.
	decoy string
}

// New returns a ready service.
func New(store Store, secrets Secrets, now kernel.Clock, newID kernel.IDs) *Service {
	return &Service{Store: store, Secrets: secrets, Now: now, NewID: newID, LineFrom: FromNowhere, decoy: secrets.HashPassword("decoy"),
		mailsTo:    Quota{Max: 3, Window: time.Hour},
		mailsFrom:  Quota{Max: 10, Window: time.Hour},
		guestsFrom: Quota{Max: 100, Window: time.Hour},
		attempts:   Quota{Max: 1, Window: AttemptLength},
		begun:      Quota{Max: maxBegun, Window: WayLength},
	}
}

// Create adds an account and returns its first password. The command line uses it for
// the first admin, and for one that ends by itself after a while: "24h"; empty is for
// good.
func (s *Service) Create(ctx context.Context, email, name string, admin bool, lasts string) (Account, string, error) {
	email, err := cleanEmail(email)
	if err != nil {
		return Account{}, "", err
	}
	if name, err = cleanName(name); err != nil {
		return Account{}, "", err
	}
	a := Account{ID: s.NewID(), Email: email, Name: name, Admin: admin, CreatedAt: s.Now()}
	if lasts != "" {
		d, err := length(lasts)
		if err != nil {
			return Account{}, "", err
		}
		a.EndsAt = a.CreatedAt.Add(d)
	}
	password := s.Secrets.NewPassword()
	a.PasswordHash = s.Secrets.HashPassword(password)
	return a, password, s.Store.Insert(ctx, a)
}

// CreateBy is Create for a signed-in admin.
func (s *Service) CreateBy(ctx context.Context, actor kernel.Actor, email, name string, admin bool) (Account, string, error) {
	if err := actor.Manages(); err != nil {
		return Account{}, "", err
	}
	return s.Create(ctx, email, name, admin, "")
}

// List returns every account to an admin. Those that idp keeps are called as there.
func (s *Service) List(ctx context.Context, actor kernel.Actor) ([]Account, error) {
	if err := actor.Manages(); err != nil {
		return nil, err
	}
	all, err := s.Store.List(ctx)
	for i, a := range all {
		all[i] = s.asThere(a)
	}
	return all, err
}

// SignInEnd is how typing address and password ended: as if they had come back from
// idp, or they go there now.
type SignInEnd struct {
	Arrival
	// Address is where, and Away the token of that way.
	Address, Away string
}

// SignIn checks what somebody typed. If no account that is kept here has the address,
// idp is asked, if KataLab is connected with it. The password of an account here never
// goes there because of a typing mistake. Nothing says what was wrong.
func (s *Service) SignIn(ctx context.Context, t Typing, next string) (SignInEnd, error) {
	t = t.clean()
	a, how, err := s.typed(ctx, t)
	if err != nil {
		return SignInEnd{}, err
	}
	switch how {
	case typedRight:
		a, token, err := s.start(ctx, a, "")
		return SignInEnd{Arrival: Arrival{Next: next, Session: token, Account: a}}, err
	case typedWrong:
		return SignInEnd{}, s.wrongWords()
	}
	return s.typedThere(ctx, t, next)
}

// typedThere asks idp.
func (s *Service) typedThere(ctx context.Context, t Typing, next string) (SignInEnd, error) {
	there, connected := s.there()
	if !connected {
		s.unknown(t)
		return SignInEnd{}, s.wrongWords()
	}
	typed, err := s.Line.SignIn(ctx, t)
	if problem := Problem(""); errors.As(err, &problem) {
		switch problem {
		case NotAllowed:
			s.unknown(t)
			return SignInEnd{}, s.wrongWords()
		case Wrong:
			s.throttle.Failed(t.key(), s.Now())
			return SignInEnd{}, s.wrongWords()
		case SlowDown:
			return SignInEnd{}, kernel.Fail(kernel.Exhausted, "too many attempts; try again later, or sign in with %s", there.Label)
		case Offline:
			return SignInEnd{}, wrongOrAway(there.Label)
		}
		return SignInEnd{}, kernel.Fail(kernel.Unavailable, "%s has not confirmed this sign-in; try again", there.Label)
	}
	if err != nil {
		return SignInEnd{}, err
	}
	w := Way{Wish: WishSignIn, Next: next}
	if typed.Address != "" {
		w.Trip = typed.Trip
		token, err := s.keep(ctx, w)
		return SignInEnd{Address: typed.Address, Away: token}, err
	}
	s.throttle.Succeeded(t.key())
	end := SignInEnd{Arrival: Arrival{Wish: w.Wish, Next: next}}
	return end, s.arrived(ctx, w, typed.Who, nil, &end.Arrival)
}

// wrongWords do not say what was wrong, and not whether idp was asked: while it does
// not answer, that would tell who keeps the account.
func (s *Service) wrongWords() error {
	if t, connected := s.there(); connected && !s.Line.Heard() {
		return wrongOrAway(t.Label)
	}
	return wrongPassword()
}

func wrongPassword() error {
	return kernel.Fail(kernel.Unauthenticated, "e-mail or password is wrong")
}

func wrongOrAway(idp string) error {
	return kernel.Fail(kernel.Unauthenticated, "e-mail or password is wrong, or %s keeps this account and does not answer; then try again later", idp)
}

func manyFailed() error {
	return kernel.Fail(kernel.Exhausted, "too many failed sign-ins; try again in a few minutes")
}

// with returns the accounts with this address, without those that have ended.
func (s *Service) with(ctx context.Context, email string) ([]Account, error) {
	list, err := s.Store.ByEmail(ctx, email)
	return slices.DeleteFunc(list, func(a Account) bool { return a.ended(s.Now()) }), err
}

// clean is the same with the e-mail address as it is stored.
func (t Typing) clean() Typing {
	t.Email = strings.ToLower(strings.TrimSpace(t.Email))
	return t
}

func (t Typing) key() string { return t.Email + " " + t.Client }

// unknown counts an address without an account like a wrong password, and takes as
// long.
func (s *Service) unknown(t Typing) {
	s.Secrets.VerifyPassword(s.decoy, t.Password)
	s.throttle.Failed(t.key(), s.Now())
}

// outcome of what somebody typed, as far as accounts are concerned that are kept here.
type outcome int

const (
	typedRight outcome = iota + 1
	typedWrong
	// typedUnknown: no account here has the address.
	typedUnknown
)

func (s *Service) typed(ctx context.Context, t Typing) (Account, outcome, error) {
	if len(t.Email) > maxEmail {
		return Account{}, typedWrong, nil // no account has it, and the throttle need not remember it
	}
	if s.throttle.Blocked(t.key(), s.Now()) {
		return Account{}, 0, manyFailed()
	}
	same, err := s.with(ctx, t.Email)
	if err != nil {
		return Account{}, 0, err
	}
	a, found := keptHere(same)
	if !found {
		return Account{}, typedUnknown, nil
	}
	if a.PasswordHash == "" {
		s.unknown(t) // Google opens it, and nothing else
		return Account{}, typedWrong, nil
	}
	if !s.Secrets.VerifyPassword(a.PasswordHash, t.Password) {
		s.throttle.Failed(t.key(), s.Now())
		return Account{}, typedWrong, nil
	}
	s.throttle.Succeeded(t.key())
	return a, typedRight, nil
}

// start begins a session. sid is the one at idp that it hangs on; without one, idp is
// asked how the account stands, if it is connected.
func (s *Service) start(ctx context.Context, a Account, sid string) (Account, string, error) {
	if sid == "" {
		if err := s.stands(ctx, "", s.atIdp(a)).refusal(s.LabelOf(a.Idp.Issuer)); err != nil {
			return Account{}, "", fmt.Errorf("%w: %w", err, ErrIdpSaysNo)
		}
	}
	token := s.Secrets.NewToken()
	return a, token, s.Store.StartSession(ctx, s.session(a, token, sid))
}

func (s *Service) session(a Account, token, sid string) Session {
	now := s.Now()
	v := Session{TokenHash: s.Secrets.HashToken(token), AccountID: a.ID, CreatedAt: now, ExpiresAt: now.Add(SessionLength), Sid: sid}
	if !a.EndsAt.IsZero() && a.EndsAt.Before(v.ExpiresAt) {
		v.ExpiresAt = a.EndsAt
	}
	return v
}

// SignOut ends one session, whether it goes on or not.
func (s *Service) SignOut(ctx context.Context, token string) error {
	session := s.Secrets.HashToken(token)
	v, err := s.Store.BySession(ctx, session, s.Now())
	if err != nil && !kernel.Is(err, kernel.NotFound) {
		return err
	}
	if err := s.Store.EndSession(ctx, session); err != nil {
		return err
	}
	s.forget(ctx, v.Sid)
	return nil
}

// ChangePassword sets a new password where the account is kept, and ends every other
// session. If it returns an address, nothing is changed: they do it there. from is
// their network address.
func (s *Service) ChangePassword(ctx context.Context, c Caller, current, next, from string) (address string, err error) {
	if c.Account.KeptBy != "" {
		return s.changeThere(ctx, c, current, next, from)
	}
	if c.Account.PasswordHash == "" {
		return "", kernel.Fail(kernel.Precondition, "you have no password yet; get one with \"Forgot password\" on the sign-in page")
	}
	if !s.Secrets.VerifyPassword(c.Account.PasswordHash, current) {
		return "", kernel.Fail(kernel.Invalid, "the current password is wrong")
	}
	if err := checkNewPassword(next); err != nil {
		return "", err
	}
	ended, err := s.Store.SetPassword(ctx, c.Account.ID, s.Secrets.HashPassword(next), s.Secrets.HashToken(c.Token))
	if err != nil {
		return "", err
	}
	s.forget(ctx, ended...)
	s.tell(ctx, Happened{What: PasswordChanged, Account: c.Account})
	return "", nil
}

func (s *Service) changeThere(ctx context.Context, c Caller, current, next, from string) (string, error) {
	if !c.connected {
		return "", kernel.Fail(kernel.Unavailable, "%s keeps this password and cannot be reached; try again later", c.idp)
	}
	if c.sid == "" {
		return "", kernel.Fail(kernel.Precondition, "sign out, then in again with %s: it keeps this password", c.idp)
	}
	address, err := s.Line.ChangePassword(ctx, Change{Sid: c.sid, Current: current, Next: next, Address: from})
	problem := Problem("")
	if !errors.As(err, &problem) {
		return address, err
	}
	switch problem {
	case Wrong:
		return "", kernel.Fail(kernel.Invalid, "the current password is wrong")
	case SlowDown:
		return "", kernel.Fail(kernel.Exhausted, "too many attempts; try again later, or change it at %s", c.idp)
	case NotAllowed:
		return "", kernel.Fail(kernel.Precondition, "this password can only be changed at %s itself", c.idp)
	case NoSession:
		return "", kernel.Fail(kernel.Precondition, "sign out, then in again with %s first", c.idp)
	}
	return "", kernel.Fail(kernel.Unavailable, "%s did not answer, so nobody knows whether the password is changed; try to sign in with the new one", c.idp)
}

package account

import (
	"context"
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
	Google Google
	Idp    Idp

	throttle                       Throttle
	mailsTo, mailsFrom, guestsFrom Quota
	// attempts are those that came back from the identity provider.
	attempts Quota
	// decoy is checked for unknown e-mails, so they take as long as a wrong
	// password.
	decoy string
}

// New returns a ready service.
func New(store Store, secrets Secrets, now kernel.Clock, newID kernel.IDs) *Service {
	return &Service{Store: store, Secrets: secrets, Now: now, NewID: newID, decoy: secrets.HashPassword("decoy"),
		mailsTo:    Quota{Max: 3, Window: time.Hour},
		mailsFrom:  Quota{Max: 10, Window: time.Hour},
		guestsFrom: Quota{Max: 100, Window: time.Hour},
		attempts:   Quota{Max: 1, Window: AttemptLength},
	}
}

// Create adds an account and returns its first password. The command line
// uses it for the first admin.
func (s *Service) Create(ctx context.Context, email, name string, admin bool) (Account, string, error) {
	email, err := cleanEmail(email)
	if err != nil {
		return Account{}, "", err
	}
	if name, err = cleanName(name); err != nil {
		return Account{}, "", err
	}
	password := s.Secrets.NewPassword()
	a := Account{
		ID: s.NewID(), Email: email, Name: name, PasswordHash: s.Secrets.HashPassword(password),
		Admin: admin, CreatedAt: s.Now(),
	}
	return a, password, s.Store.Insert(ctx, a)
}

// CreateBy is Create for a signed-in admin.
func (s *Service) CreateBy(ctx context.Context, actor kernel.Actor, email, name string, admin bool) (Account, string, error) {
	if err := adminOnly(actor); err != nil {
		return Account{}, "", err
	}
	return s.Create(ctx, email, name, admin)
}

// List returns every account to an admin.
func (s *Service) List(ctx context.Context, actor kernel.Actor) ([]Account, error) {
	if err := adminOnly(actor); err != nil {
		return nil, err
	}
	return s.Store.List(ctx)
}

// SignIn checks the password and starts a session. client is the caller's
// network address, for the throttle. The answer does not say whether the
// e-mail or the password was wrong.
func (s *Service) SignIn(ctx context.Context, email, password, client string) (Account, string, error) {
	wrong := kernel.Fail(kernel.Unauthenticated, "e-mail or password is wrong")
	email = strings.ToLower(strings.TrimSpace(email))
	if len(email) > maxEmail {
		return Account{}, "", wrong // no account has it, and the throttle need not remember it
	}
	key := email + " " + client
	if s.throttle.Blocked(key, s.Now()) {
		return Account{}, "", kernel.Fail(kernel.Exhausted, "too many failed sign-ins; try again in a few minutes")
	}
	a, err := s.Store.ByEmail(ctx, email)
	if err != nil && !kernel.Is(err, kernel.NotFound) {
		return Account{}, "", err
	}
	hash, none := a.PasswordHash, err != nil || a.PasswordHash == ""
	if none {
		hash = s.decoy
	}
	if ok := s.Secrets.VerifyPassword(hash, password); !ok || none {
		s.throttle.Failed(key, s.Now())
		return Account{}, "", wrong
	}
	s.throttle.Succeeded(key)
	return s.start(ctx, a)
}

// Authenticate returns the account of a session token.
func (s *Service) Authenticate(ctx context.Context, token string) (Account, error) {
	signIn := kernel.Fail(kernel.Unauthenticated, "please sign in")
	if token == "" {
		return Account{}, signIn
	}
	a, err := s.Store.BySession(ctx, s.Secrets.HashToken(token), s.Now())
	if kernel.Is(err, kernel.NotFound) {
		return Account{}, signIn
	}
	return a, err
}

// SignOut ends one session.
func (s *Service) SignOut(ctx context.Context, token string) error {
	return s.Store.EndSession(ctx, s.Secrets.HashToken(token))
}

// ChangePassword sets a new password and ends every other session.
func (s *Service) ChangePassword(ctx context.Context, a Account, token, current, next string) error {
	if a.PasswordHash == "" {
		return kernel.Fail(kernel.Precondition, "you have no password yet; get one with \"Forgot password\" on the sign-in page")
	}
	if !s.Secrets.VerifyPassword(a.PasswordHash, current) {
		return kernel.Fail(kernel.Invalid, "the current password is wrong")
	}
	if err := checkNewPassword(next); err != nil {
		return err
	}
	return s.Store.SetPassword(ctx, a.ID, s.Secrets.HashPassword(next), s.Secrets.HashToken(token))
}

func adminOnly(actor kernel.Actor) error {
	if !actor.Admin {
		return kernel.Fail(kernel.Forbidden, "only an admin can do this")
	}
	return nil
}

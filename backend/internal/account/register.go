package account

import (
	"context"
	"fmt"
	"time"

	"katalab/internal/kernel"
)

const (
	registerFor = 24 * time.Hour
	passwordFor = time.Hour
	// GuestLength is how long a browser is remembered after its last visit.
	GuestLength = 30 * 24 * time.Hour
)

// Options are what the operator has switched on.
type Options struct {
	// Registration lets people make accounts by themselves.
	Registration bool
	// Guests may look around and run code without an account.
	Guests bool
	// URL is the public address, for the links in mails.
	URL string
}

func (s *Service) mail(ctx context.Context, m Mail) error {
	if err := s.Mailer.Send(ctx, m); err != nil {
		return fmt.Errorf("%w: %w", kernel.Fail(kernel.Unavailable, "the mail could not be sent; try again later"), err)
	}
	return nil
}

// mayMail checks the limits before anything is stored or sent.
func (s *Service) mayMail(to, client string) error {
	if s.Mailer == nil {
		return kernel.Fail(kernel.Precondition, "this server sends no mails; ask its operator")
	}
	if !s.mailsFrom.Take(client, s.Now()) || !s.mailsTo.Take(to, s.Now()) {
		return kernel.Fail(kernel.Exhausted, "too many mails for now; look into your mailbox, or try again in an hour")
	}
	return nil
}

// link stores what a link stands for and returns its address. The token is
// behind the #, so it appears in no log.
func (s *Service) link(ctx context.Context, l Link, valid time.Duration, page string) (string, error) {
	token, now := s.Secrets.NewToken(), s.Now()
	l.TokenHash, l.ExpiresAt = s.Secrets.HashToken(token), now.Add(valid)
	return s.Options.URL + page + "#" + token, s.Store.PutLink(ctx, l, now)
}

// Register sends a mail with a link that makes the account. The answer is
// the same for an address that has one already; only the mail differs.
func (s *Service) Register(ctx context.Context, name, email, password, client string) error {
	if !s.Options.Registration {
		return ErrClosed
	}
	email, err := cleanEmail(email)
	if err != nil {
		return err
	}
	if name, err = cleanName(name); err != nil {
		return err
	}
	if err := checkNewPassword(password); err != nil {
		return err
	}
	if err := s.mayMail(email, client); err != nil {
		return err
	}
	hash := s.Secrets.HashPassword(password)
	// The name is not in the mail: anybody could write anything in there to
	// anybody.
	m := Mail{To: email, Subject: "Your KataLab account"}
	_, err = s.Store.ByEmail(ctx, email)
	switch {
	case err == nil:
		m.Text = fmt.Sprintf(`Hello,

somebody, probably you, wanted to register at KataLab with this address.
There is already an account for it. Sign in here:

%s/login

If you have forgotten your password, get a new one there. If this was not
you, you can ignore this mail.
`, s.Options.URL)
	case kernel.Is(err, kernel.NotFound):
		url, err := s.link(ctx, Link{Purpose: Registering, Email: email, Name: name, PasswordHash: hash}, registerFor, "/confirm")
		if err != nil {
			return err
		}
		m.Text = fmt.Sprintf(`Hello,

welcome to KataLab. Confirm your address with this link, and your account is
ready:

%s

The link works once and for 24 hours. If you did not register, you can ignore
this mail; nothing happens then.
`, url)
	default:
		return err
	}
	return s.mail(ctx, m)
}

func badLink() error {
	return kernel.Fail(kernel.NotFound, "this link is too old or was used already")
}

// Confirm makes the account of a registration and signs in.
func (s *Service) Confirm(ctx context.Context, token string) (Account, string, error) {
	l, err := s.Store.TakeLink(ctx, s.Secrets.HashToken(token), Registering, s.Now())
	if kernel.Is(err, kernel.NotFound) {
		return Account{}, "", badLink()
	}
	if err != nil {
		return Account{}, "", err
	}
	a := Account{ID: s.NewID(), Email: l.Email, Name: l.Name, PasswordHash: l.PasswordHash, CreatedAt: s.Now()}
	if err := s.Store.Insert(ctx, a); err != nil {
		return Account{}, "", err
	}
	return s.start(ctx, a)
}

// ForgotPassword sends a link for a new password. An address without an
// account gets a mail too, which says so: the answer must not tell.
func (s *Service) ForgotPassword(ctx context.Context, email, client string) error {
	email, err := cleanEmail(email)
	if err != nil {
		return err
	}
	if err := s.mayMail(email, client); err != nil {
		return err
	}
	m := Mail{To: email, Subject: "Your KataLab password"}
	_, err = s.Store.ByEmail(ctx, email)
	switch {
	case err == nil:
		url, err := s.link(ctx, Link{Purpose: NewPassword, Email: email}, passwordFor, "/password")
		if err != nil {
			return err
		}
		m.Text = fmt.Sprintf(`Hello,

with this link you choose a new password for KataLab:

%s

It works once and for one hour. If you did not ask for it, you can ignore
this mail; your password stays as it is.
`, url)
	case kernel.Is(err, kernel.NotFound):
		m.Text = fmt.Sprintf(`Hello,

somebody, probably you, asked for a new password for KataLab. But there is no
account with this address. Perhaps you used another one?

%s

If this was not you, you can ignore this mail.
`, s.Options.URL)
	default:
		return err
	}
	return s.mail(ctx, m)
}

// ResetPassword sets a new password with a link, ends every session and
// signs in.
func (s *Service) ResetPassword(ctx context.Context, token, password string) (Account, string, error) {
	// First, so that a password that is too short does not use up the link.
	if err := checkNewPassword(password); err != nil {
		return Account{}, "", err
	}
	l, err := s.Store.TakeLink(ctx, s.Secrets.HashToken(token), NewPassword, s.Now())
	if kernel.Is(err, kernel.NotFound) {
		return Account{}, "", badLink()
	}
	if err != nil {
		return Account{}, "", err
	}
	a, err := s.Store.ByEmail(ctx, l.Email)
	if kernel.Is(err, kernel.NotFound) {
		return Account{}, "", badLink() // deleted in the meantime
	}
	if err != nil {
		return Account{}, "", err
	}
	if err := s.Store.SetPassword(ctx, a.ID, s.Secrets.HashPassword(password), []byte{}); err != nil {
		return Account{}, "", err
	}
	return s.start(ctx, a)
}

// Why nobody is signed in with Google, where the kind alone does not say it.
var (
	ErrNoGoogle    = kernel.Fail(kernel.Precondition, "signing in with Google is not set up")
	ErrInterrupted = kernel.Fail(kernel.Invalid, "the sign-in was interrupted; please try again")
	ErrUnconfirmed = kernel.Fail(kernel.Forbidden, "Google has not confirmed your e-mail address")
	ErrBadAddress  = kernel.Fail(kernel.Invalid, "Google did not send a valid e-mail address")
	ErrOtherGoogle = kernel.Fail(kernel.Forbidden, "this account is connected with another Google account")
	ErrClosed      = kernel.Fail(kernel.Precondition, "registration is switched off")
)

// BeginGoogle returns where to send the browser.
func (s *Service) BeginGoogle(ctx context.Context) (string, Attempt, error) {
	if s.Google == nil {
		return "", Attempt{}, ErrNoGoogle
	}
	return s.Google.Begin(ctx)
}

// FinishGoogle signs in who comes back from Google. The same confirmed
// address means the same account; an unknown one gets a new account.
func (s *Service) FinishGoogle(ctx context.Context, at Attempt, state, code string) (Account, string, error) {
	if s.Google == nil {
		return Account{}, "", ErrNoGoogle
	}
	who, err := s.Google.Finish(ctx, at, state, code)
	if err != nil {
		return Account{}, "", err
	}
	a, err := s.Store.ByGoogle(ctx, who.Sub)
	if err == nil {
		return s.start(ctx, a)
	}
	if !kernel.Is(err, kernel.NotFound) {
		return Account{}, "", err
	}
	if !who.Verified {
		return Account{}, "", ErrUnconfirmed
	}
	email, err := cleanEmail(who.Email)
	if err != nil {
		return Account{}, "", ErrBadAddress
	}
	a, err = s.Store.ByEmail(ctx, email)
	switch {
	case err == nil:
		if a.GoogleSub != "" {
			return Account{}, "", ErrOtherGoogle
		}
		if err := s.Store.LinkGoogle(ctx, a.ID, who.Sub); err != nil {
			return Account{}, "", err
		}
		a.GoogleSub = who.Sub
		return s.start(ctx, a)
	case !kernel.Is(err, kernel.NotFound):
		return Account{}, "", err
	case !s.Options.Registration:
		return Account{}, "", ErrClosed
	}
	name, err := cleanName(who.Name)
	if err != nil {
		name = "KataLab user"
	}
	a = Account{ID: s.NewID(), Email: email, Name: name, GoogleSub: who.Sub, CreatedAt: s.Now()}
	if err := s.Store.Insert(ctx, a); err != nil {
		return Account{}, "", err
	}
	return s.start(ctx, a)
}

// Delete removes an account with everything in it. email is typed again as
// a confirmation, password is needed if there is one.
func (s *Service) Delete(ctx context.Context, a Account, email, password string) error {
	if typed, err := cleanEmail(email); err != nil || typed != a.Email {
		return kernel.Fail(kernel.Invalid, "type the e-mail address of this account to confirm")
	}
	if a.PasswordHash != "" && !s.Secrets.VerifyPassword(a.PasswordHash, password) {
		return kernel.Fail(kernel.Invalid, "the password is wrong")
	}
	if a.Admin {
		n, err := s.Store.Admins(ctx)
		if err != nil {
			return err
		}
		if n < 2 {
			return kernel.Fail(kernel.Precondition, "you are the last admin; make somebody else an admin first")
		}
	}
	return s.Store.Delete(ctx, a)
}

// Guest returns the actor of a browser without a session. Its ID is zero as
// long as the browser is not known.
func (s *Service) Guest(ctx context.Context, token string) (kernel.Actor, error) {
	if !s.Options.Guests {
		return kernel.Actor{}, kernel.Fail(kernel.Unauthenticated, "please sign in")
	}
	a := kernel.Actor{Guest: true}
	if token == "" {
		return a, nil
	}
	now := s.Now()
	id, err := s.Store.Guest(ctx, s.Secrets.HashToken(token), now, now.Add(-GuestLength))
	if kernel.Is(err, kernel.NotFound) {
		return a, nil
	}
	a.ID = id
	return a, err
}

// Welcome remembers a new guest and returns the token for the browser.
func (s *Service) Welcome(ctx context.Context, client string) (kernel.Actor, string, error) {
	now := s.Now()
	if !s.guestsFrom.Take(client, now) {
		return kernel.Actor{}, "", kernel.Fail(kernel.Exhausted, "too many new guests from your network; try again later, or sign in")
	}
	a, token := kernel.Actor{ID: s.NewID(), Guest: true}, s.Secrets.NewToken()
	return a, token, s.Store.PutGuest(ctx, a.ID, s.Secrets.HashToken(token), now, now.Add(-GuestLength))
}

// start begins a session.
func (s *Service) start(ctx context.Context, a Account) (Account, string, error) {
	token, now := s.Secrets.NewToken(), s.Now()
	return a, token, s.Store.StartSession(ctx, Session{
		TokenHash: s.Secrets.HashToken(token), AccountID: a.ID, CreatedAt: now, ExpiresAt: now.Add(SessionLength),
	})
}

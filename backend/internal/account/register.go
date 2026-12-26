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
	undoFor     = 30 * 24 * time.Hour
	// ProofLength is how long a sign-in with Google, or a connection with the
	// identity provider, waits for its code.
	ProofLength = time.Hour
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
	// IdpName is what people call the identity provider that is configured by hand.
	IdpName string
}

func (s *Service) mail(ctx context.Context, m Mail) error {
	if err := s.Mailer.Send(ctx, m); err != nil {
		return fmt.Errorf("%w: %w", ErrMailFailed, err)
	}
	return nil
}

// mayMail checks the limits before anything is stored or sent.
func (s *Service) mayMail(to, client string) error {
	if s.Mailer == nil {
		return ErrNoMail
	}
	if !s.mailsFrom.Take(client, s.Now()) || !s.mailsTo.Take(to, s.Now()) {
		return ErrManyMails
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
	same, err := s.with(ctx, email)
	if err != nil {
		return err
	}
	if len(same) > 0 {
		m.Text = fmt.Sprintf(`Hello,

somebody, probably you, wanted to register at KataLab with this address.
There is already an account for it. Sign in here:

%s/login

%s If this was not
you, you can ignore this mail.
`, s.Options.URL, s.forgotten(same))
	} else {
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
	}
	return s.mail(ctx, m)
}

// forgotten says where people with this address get a new password.
func (s *Service) forgotten(same []Account) string {
	if _, here := keptHere(same); here {
		return "If you have forgotten your password, get a new one there."
	}
	return "Its password is that of " + s.LabelOf(same[0].KeptBy) + "."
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
	// Somebody with this address may have come from idp in the meantime.
	same, err := s.with(ctx, l.Email)
	if err != nil {
		return Account{}, "", err
	}
	if len(same) > 0 {
		return Account{}, "", kernel.Fail(kernel.Exists, "there is already an account for %s", l.Email)
	}
	a := Account{ID: s.NewID(), Email: l.Email, Name: l.Name, PasswordHash: l.PasswordHash, CreatedAt: s.Now()}
	if err := s.Store.Insert(ctx, a); err != nil {
		return Account{}, "", err
	}
	return s.start(ctx, a, "")
}

// ForgotPassword sends a link for a new password. An address without an account, or
// with one that idp keeps, gets a mail too, which says so: the answer must not tell.
func (s *Service) ForgotPassword(ctx context.Context, email, client string) error {
	email, err := cleanEmail(email)
	if err != nil {
		return err
	}
	if err := s.mayMail(email, client); err != nil {
		return err
	}
	m := Mail{To: email, Subject: "Your KataLab password"}
	same, err := s.with(ctx, email)
	if err != nil {
		return err
	}
	_, here := keptHere(same)
	switch {
	case here:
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
	case len(same) > 0 && same[0].KeptBy != "":
		m.Text = fmt.Sprintf(`Hello,

somebody, probably you, asked for a new password for KataLab. But your account
and its password are kept by %s. Get a new one there:

%s

If this was not you, you can ignore this mail.
`, s.LabelOf(same[0].KeptBy), same[0].KeptBy)
	default:
		m.Text = fmt.Sprintf(`Hello,

somebody, probably you, asked for a new password for KataLab. But there is no
account with this address. Perhaps you used another one?

%s

If this was not you, you can ignore this mail.
`, s.Options.URL)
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
	same, err := s.with(ctx, l.Email)
	if err != nil {
		return Account{}, "", err
	}
	a, here := keptHere(same)
	if !here {
		return Account{}, "", badLink() // deleted in the meantime, or moved to idp
	}
	ended, err := s.Store.SetPassword(ctx, a.ID, s.Secrets.HashPassword(password), []byte{})
	if err != nil {
		return Account{}, "", err
	}
	s.forget(ctx, ended...)
	return s.start(ctx, a, "")
}

// Why nobody is signed in with Google, where the kind alone does not say it.
var (
	ErrNoGoogle    = kernel.Fail(kernel.Precondition, "signing in with Google is not set up")
	ErrInterrupted = kernel.Fail(kernel.Invalid, "the sign-in was interrupted; please try again")
	ErrUnconfirmed = kernel.Fail(kernel.Forbidden, "Google has not confirmed your e-mail address")
	ErrBadAddress  = kernel.Fail(kernel.Invalid, "Google did not send a valid e-mail address")
	ErrOtherGoogle = kernel.Fail(kernel.Forbidden, "this account is connected with another Google account")
	ErrKeptByIdp   = kernel.Fail(kernel.Forbidden, "the account with this address is kept by the identity service; sign in there")
	ErrIdpSaysNo   = kernel.Fail(kernel.Forbidden, "the identity service does not let this account in")
	ErrClosed      = kernel.Fail(kernel.Precondition, "registration is switched off")
	ErrNoMail      = kernel.Fail(kernel.Precondition, "this server sends no mails; ask its operator")
	ErrManyMails   = kernel.Fail(kernel.Exhausted, "too many mails for now; look into your mailbox, or try again in an hour")
	ErrMailFailed  = kernel.Fail(kernel.Unavailable, "the mail could not be sent; try again later")
)

// BeginGoogle returns where to send the browser.
func (s *Service) BeginGoogle(ctx context.Context) (string, Attempt, error) {
	if s.Google == nil {
		return "", Attempt{}, ErrNoGoogle
	}
	return s.Google.Begin(ctx)
}

// FinishGoogle signs in who comes back from Google and returns the session.
// Who is connected already is found by Google's name for them. Otherwise the
// address decides, but only if Google speaks for it; if not, a code goes to
// the address, and proof is what the browser has to keep for ConfirmGoogle.
func (s *Service) FinishGoogle(ctx context.Context, at Attempt, state, code, client string) (session, proof string, err error) {
	if s.Google == nil {
		return "", "", ErrNoGoogle
	}
	who, err := s.Google.Finish(ctx, at, state, code)
	if err != nil {
		return "", "", err
	}
	a, err := s.Store.ByGoogle(ctx, who.Sub)
	if kernel.Is(err, kernel.NotFound) {
		if !who.Verified {
			return "", "", ErrUnconfirmed
		}
		if who.Email, err = cleanEmail(who.Email); err != nil {
			return "", "", ErrBadAddress
		}
		if !who.SpeaksForAddress() {
			proof, err = s.askForCode(ctx, Link{Purpose: ProvingGoogle, Email: who.Email, Name: who.Name, GoogleSub: who.Sub}, client, codeForGoogle)
			return "", proof, err
		}
		a, err = s.join(ctx, who, true)
	}
	if err != nil {
		return "", "", err
	}
	_, session, err = s.start(ctx, a, "")
	return session, "", err
}

// askForCode sends a code to the address of l, in the words of text, and
// returns the other half of the proof, for the browser. Both are needed: with a
// link that works anywhere, a click of who reads the mail would finish what a
// stranger began. Nothing here looks whether there is an account, so nothing
// tells.
func (s *Service) askForCode(ctx context.Context, l Link, client string, text func(code string) string) (string, error) {
	if err := s.mayMail(l.Email, client); err != nil {
		return "", err
	}
	proof, code, now := s.Secrets.NewToken(), s.Secrets.NewCode(), s.Now()
	l.TokenHash, l.ExpiresAt = s.Secrets.HashToken(proof+code), now.Add(ProofLength)
	if err := s.Store.PutLink(ctx, l, now); err != nil {
		return "", err
	}
	return proof, s.mail(ctx, Mail{To: l.Email, Subject: "Your code for KataLab", Text: text(code[:5] + "-" + code[5:])})
}

func codeForGoogle(code string) string {
	return fmt.Sprintf(`Hello,

somebody, probably you, is signing in to KataLab with a Google account that
has this address. This is the code for the page where they began:

%s

It works once and for one hour. If this was not you, ignore this mail and give
the code to nobody; nothing happens then.
`, code)
}

func wrongCode() error { return kernel.Fail(kernel.Invalid, "this code is wrong or too old") }

// takeCode returns what a code stands for, together with the browser's half of
// the proof. Codes are too long to be guessed within their hour, so wrong ones
// are not counted.
func (s *Service) takeCode(ctx context.Context, p Purpose, proof, code string) (Link, error) {
	l, err := s.Store.TakeLink(ctx, s.Secrets.HashToken(proof+cleanCode(code)), p, s.Now())
	if kernel.Is(err, kernel.NotFound) {
		return Link{}, wrongCode()
	}
	return l, err
}

// ConfirmGoogle finishes a sign-in with the code of the mail, in the browser
// that began it.
func (s *Service) ConfirmGoogle(ctx context.Context, proof, code string) (Account, string, error) {
	if proof == "" {
		return Account{}, "", kernel.Fail(kernel.NotFound, "no sign-in waits for a code in this browser; sign in with Google again")
	}
	l, err := s.takeCode(ctx, ProvingGoogle, proof, code)
	if err != nil {
		return Account{}, "", err
	}
	// Perhaps it was connected in the meantime, by an earlier code.
	a, err := s.Store.ByGoogle(ctx, l.GoogleSub)
	if kernel.Is(err, kernel.NotFound) {
		a, err = s.join(ctx, Identity{Sub: l.GoogleSub, Email: l.Email, Name: l.Name}, false)
	}
	if err != nil {
		return Account{}, "", err
	}
	return s.start(ctx, a, "")
}

// join connects a Google identity with the account of its address, or makes
// one. The address is proven; notify is for who has read no mail for it yet. An
// address decides only about accounts that are kept here: who is who at idp says
// idp, and two people can swap their addresses there.
func (s *Service) join(ctx context.Context, who Identity, notify bool) (Account, error) {
	same, err := s.with(ctx, who.Email)
	if err != nil {
		return Account{}, err
	}
	a, here := keptHere(same)
	switch {
	case here:
		if a.GoogleSub != "" {
			return Account{}, ErrOtherGoogle
		}
		// First the mail: nothing is connected that the owner cannot hear of.
		if notify && s.Mailer != nil {
			if err := s.tellConnected(ctx, a, who.Sub); err != nil {
				return Account{}, err
			}
		}
		a.GoogleSub = who.Sub
		return a, s.Store.LinkGoogle(ctx, a.ID, who.Sub)
	case len(same) > 0:
		return Account{}, ErrKeptByIdp
	case !s.Options.Registration:
		return Account{}, ErrClosed
	}
	name, err := cleanName(who.Name)
	if err != nil {
		name = "KataLab user"
	}
	a = Account{ID: s.NewID(), Email: who.Email, Name: name, GoogleSub: who.Sub, CreatedAt: s.Now()}
	return a, s.Store.Insert(ctx, a)
}

// tellConnected sends the link that undoes a connection. It does not ask
// mayMail: who uses up the mails of an address must not silence this one, and
// an account is connected only once.
func (s *Service) tellConnected(ctx context.Context, a Account, sub string) error {
	url, err := s.link(ctx, Link{Purpose: UndoingGoogle, Email: a.Email, GoogleSub: sub}, undoFor, "/google/undo")
	if err != nil {
		return err
	}
	return s.mail(ctx, Mail{To: a.Email, Subject: "Google is connected with your KataLab account", Text: fmt.Sprintf(`Hello,

somebody, probably you, signed in to KataLab with the Google account that has
this address. It is connected with your account now: you can sign in with
Google or with your password.

If this was not you, undo it with this link:

%s

It disconnects Google and signs out every browser; your password and your work
stay as they are. The link works once and for 30 days.
`, url)})
}

// DisconnectGoogle undoes a connection with the link of the mail about it. The
// account has a password to go on with, here or at idp, or it could not have been
// without Google before.
func (s *Service) DisconnectGoogle(ctx context.Context, token string) error {
	l, err := s.Store.TakeLink(ctx, s.Secrets.HashToken(token), UndoingGoogle, s.Now())
	if kernel.Is(err, kernel.NotFound) {
		return badLink()
	}
	if err != nil {
		return err
	}
	a, err := s.Store.ByGoogle(ctx, l.GoogleSub)
	if kernel.Is(err, kernel.NotFound) {
		return badLink() // disconnected or deleted in the meantime
	}
	if err != nil {
		return err
	}
	ended, err := s.Store.UnlinkGoogle(ctx, a.ID)
	if err == nil {
		s.forget(ctx, ended...)
	}
	return err
}

// Delete removes an account with everything in it. email is typed again as a
// confirmation, password is needed if there is one. If idp keeps it, they have to
// have signed in lately instead.
func (s *Service) Delete(ctx context.Context, c Caller, email, password string) error {
	a := c.Account
	if typed, err := cleanEmail(email); err != nil || typed != a.Email {
		return kernel.Fail(kernel.Invalid, "type the e-mail address of this account to confirm")
	}
	if a.PasswordHash != "" && !s.Secrets.VerifyPassword(a.PasswordHash, password) {
		return kernel.Fail(kernel.Invalid, "the password is wrong")
	}
	if a.KeptBy != "" {
		if err := s.confirm(c, "", ""); err != nil {
			return err
		}
	}
	if a.Admin && a.EndsAt.IsZero() {
		n, err := s.Store.Admins(ctx)
		if err != nil {
			return err
		}
		if n < 2 {
			return kernel.Fail(kernel.Precondition, "you are the last admin; make somebody else an admin first")
		}
	}
	ended, err := s.Store.Delete(ctx, a)
	if err != nil {
		return err
	}
	s.forget(ctx, ended...)
	s.changed()
	return nil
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

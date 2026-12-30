package account

import (
	"context"
	"time"

	"katalab/internal/kernel"
)

// Signing in with the operator's own identity provider, whose client is configured
// by hand (spec 014). Unlike with Google, nobody is found by an address and nobody
// gets an account by it: who has one connects it under Account, with a code by mail.
// Connected by one line it can do more: way.go.

// AttemptLength is how long somebody may take at the identity provider.
const AttemptLength = 15 * time.Minute

// Subject is a person as an identity provider knows them: its address and its
// name for them, which never changes. The zero value is nobody.
type Subject struct{ Issuer, Sub string }

// Answer is what an identity provider sends the browser back with.
type Answer struct{ State, Code, Issuer, Error string }

// Why the identity provider opens nothing, where the kind alone does not say
// it.
var (
	ErrNoIdp        = kernel.Fail(kernel.Precondition, "no identity provider is set up")
	ErrIdpRefused   = kernel.Fail(kernel.Forbidden, "the identity provider did not sign you in")
	ErrIdpUnknown   = kernel.Fail(kernel.Forbidden, "no KataLab account is connected with this account of the identity provider")
	ErrIdpTaken     = kernel.Fail(kernel.Forbidden, "this account of the identity provider is connected with another KataLab account")
	ErrIdpConnected = kernel.Fail(kernel.Precondition, "your account is connected already; disconnect it first")
)

// OpensWithoutIdp reports whether there is another way into the account.
func (a Account) OpensWithoutIdp(google bool) bool {
	return a.PasswordHash != "" || google && a.GoogleSub != ""
}

// called is what people call the identity provider of who.
func (s *Service) called(who Subject) string {
	if s.Idp != nil {
		return s.Options.IdpName
	}
	return s.LabelOf(who.Issuer)
}

// BeginIdp returns where to send the browser. To connect an account, the
// person signs in there anew, so that nobody connects whoever used the browser
// last.
func (s *Service) BeginIdp(ctx context.Context, connect bool) (string, Attempt, error) {
	if s.Idp == nil {
		return "", Attempt{}, ErrNoIdp
	}
	return s.Idp.Begin(ctx, connect)
}

// subject says who comes back from the identity provider. An attempt counts
// once.
func (s *Service) subject(ctx context.Context, at Attempt, answer Answer) (Subject, error) {
	if s.Idp == nil {
		return Subject{}, ErrNoIdp
	}
	if at.State == "" || answer.State != at.State || !s.attempts.Take(string(s.Secrets.HashToken(at.State)), s.Now()) {
		return Subject{}, ErrInterrupted
	}
	return s.Idp.Finish(ctx, at, answer)
}

// FinishIdp signs in who comes back from the identity provider and returns the
// session.
func (s *Service) FinishIdp(ctx context.Context, at Attempt, answer Answer) (string, error) {
	who, err := s.subject(ctx, at, answer)
	if err != nil {
		return "", err
	}
	a, err := s.Store.ByIdp(ctx, who)
	if kernel.Is(err, kernel.NotFound) {
		return "", ErrIdpUnknown
	}
	if err != nil {
		return "", err
	}
	_, session, err := s.start(ctx, a, "")
	return session, err
}

// mayConnect refuses what would take a connection away from somebody.
func (s *Service) mayConnect(ctx context.Context, a Account, who Subject) error {
	if a.Idp != (Subject{}) {
		return ErrIdpConnected
	}
	_, err := s.Store.ByIdp(ctx, who)
	if err == nil {
		return ErrIdpTaken
	}
	if kernel.Is(err, kernel.NotFound) {
		return nil
	}
	return err
}

// ConnectIdp prepares to connect a, which is signed in, with who comes back
// from the identity provider: a code goes to the address of the account, and
// proof is what the browser has to keep for ConfirmIdp.
func (s *Service) ConnectIdp(ctx context.Context, a Account, at Attempt, answer Answer, client string) (proof string, err error) {
	who, err := s.subject(ctx, at, answer)
	if err != nil {
		return "", err
	}
	if err := s.mayConnect(ctx, a, who); err != nil {
		return "", err
	}
	return s.askForCode(ctx, Link{Purpose: ProvingIdp, Email: a.Email, Account: a.ID, Idp: who}, Letter{Says: CodeForIdp, Idp: s.Options.IdpName}, client)
}

// ConfirmIdp connects a with the code of the mail, in the browser that began.
func (s *Service) ConfirmIdp(ctx context.Context, a Account, proof, code string) (Account, error) {
	if proof == "" {
		return Account{}, kernel.Fail(kernel.NotFound, "nothing waits for a code in this browser; begin again under Account")
	}
	l, err := s.takeCode(ctx, ProvingIdp, proof, code)
	if err != nil {
		return Account{}, err
	}
	if l.Email != a.Email { // somebody else has signed in here meanwhile
		return Account{}, wrongCode()
	}
	if err := s.mayConnect(ctx, a, l.Idp); err != nil {
		return Account{}, err
	}
	if err := s.Store.LinkIdp(ctx, a.ID, l.Idp, nil); err != nil {
		return Account{}, err
	}
	a.Idp = l.Idp
	s.tell(ctx, Happened{What: Connected, Account: a, Provider: s.Options.IdpName, Told: true})
	return a, nil
}

// DisconnectIdp undoes the connection and ends every session but this one, which goes
// on here alone.
func (s *Service) DisconnectIdp(ctx context.Context, c Caller) (Account, error) {
	a := c.Account
	if a.KeptBy != "" {
		return Account{}, kernel.Fail(kernel.Precondition, "%s keeps this account; keep it here again first", c.idp)
	}
	if !a.OpensWithoutIdp(s.Google != nil) {
		return Account{}, kernel.Fail(kernel.Precondition, "this is the only way into your account; get a password first with \"Forgot password\" on the sign-in page")
	}
	ended, err := s.Store.UnlinkIdp(ctx, a.ID, s.Secrets.HashToken(c.Token))
	if err != nil {
		return Account{}, err
	}
	s.forget(ctx, append(ended, c.sid)...)
	s.changed()
	s.tell(ctx, Happened{What: Disconnected, Account: a, Provider: s.called(a.Idp)})
	a.Idp = Subject{}
	return a, nil
}

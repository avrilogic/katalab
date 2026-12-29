package account

import (
	"context"
	"strings"
	"time"

	"katalab/internal/kernel"
)

// Who keeps an account (docu/architecture.md, "Who keeps an account"): KataLab, or
// idp. Whoever is known at idp is signed in here only as long as idp says so.

// Is says whether something that hangs on idp goes on.
type Is int

const (
	// Goes: it does.
	Goes Is = iota + 1
	// Rests: not now, because idp was not heard for more than a day. It goes on by
	// itself.
	Rests
	// Over: this session has ended at idp, for good.
	Over
	// Closed: idp has closed the account, or lets them use KataLab no more. That can
	// change.
	Closed
)

// Standing is how a session or an account stands at idp.
type Standing struct {
	Is Is
	// Sensitive: what manages something goes on, too. Not, if idp was not heard for
	// a quarter of an hour.
	Sensitive bool
}

// refusal is what a request of this session is told; nil: it goes on. idp is what
// people call it.
func (s Standing) refusal(idp string) error {
	switch s.Is {
	case Goes:
		return nil
	case Rests:
		return kernel.Fail(kernel.Unavailable, "%s has not answered for a long time, so nobody knows whether you may still be here; this goes on by itself once it is back", idp)
	case Closed:
		return kernel.Fail(kernel.Forbidden, "%s has closed your account, or does not let you use KataLab any more", idp)
	}
	return pleaseSignIn()
}

func pleaseSignIn() error { return kernel.Fail(kernel.Unauthenticated, "please sign in") }

// Visit is what is known of a session that runs.
type Visit struct {
	Account Account
	// Sid is the session at idp that it hangs on, if any.
	Sid string
	// Since is when it began.
	Since time.Time
}

// Caller is somebody who is signed in.
type Caller struct {
	Account Account
	// Token is the session's.
	Token string
	// Silent is what idp is called while it was not heard for a quarter of an hour,
	// and this is why they cannot manage anything; empty: all is well.
	Silent string

	since time.Time
	sid   string
	// at is who they are at idp, idp what that is called, and connected says whether
	// KataLab is connected with it now.
	at        Subject
	idp       string
	connected bool
}

// Actor is what other modules know of them.
func (c Caller) Actor() kernel.Actor {
	return kernel.Actor{ID: c.Account.ID, Admin: c.Account.Admin, Silent: c.Silent}
}

// There is idp as it is connected with KataLab: its name for good and the one for
// people.
type There struct{ Issuer, Label string }

// there is which idp it is, while there is a connection.
func (s *Service) there() (There, bool) {
	if s.Line == nil {
		return There{}, false
	}
	return s.Line.There()
}

// LabelOf is what people call an issuer; empty for the one of nobody.
func (s *Service) LabelOf(issuer string) string {
	if t, connected := s.there(); connected && t.Issuer == issuer {
		return t.Label
	}
	_, host, _ := strings.Cut(issuer, "://")
	return host
}

// Offers is what people can sign in with beside a password and Google: its name,
// and its address if it can keep accounts.
func (s *Service) Offers() (label, address string) {
	if s.Idp != nil {
		return s.Options.IdpName, ""
	}
	t, _ := s.there()
	return t.Label, t.Issuer
}

// atIdp is who an account is at the idp that has a say in it. That is none that is
// configured by hand, for it says nothing. While the connection is broken nobody
// knows which one it is; then every connected account counts.
func (s *Service) atIdp(a Account) Subject {
	if s.Line == nil || a.Idp == (Subject{}) {
		return Subject{}
	}
	if t, connected := s.Line.There(); connected && t.Issuer != a.Idp.Issuer {
		return Subject{}
	}
	return a.Idp
}

// stands asks how a session stands: by the one at idp that it hangs on, or by the
// account, if it began here in another way and the account is connected with idp.
func (s *Service) stands(ctx context.Context, sid string, who Subject) Standing {
	switch {
	case sid != "" && s.Line == nil:
		return Standing{Is: Over} // nobody can say any more; they sign in again
	case sid != "":
		return s.Line.Session(ctx, sid)
	case who != (Subject{}):
		return s.Line.Account(ctx, who.Sub)
	}
	return Standing{Is: Goes, Sensitive: true}
}

// visit finds the session with this hash and asks idp how it stands, if it hangs on
// it. The errors have words for whoever sent it.
func (s *Service) visit(ctx context.Context, session []byte) (Visit, Standing, error) {
	v, err := s.Store.BySession(ctx, session, s.Now())
	if kernel.Is(err, kernel.NotFound) || err == nil && v.Account.ended(s.Now()) {
		return Visit{}, Standing{}, pleaseSignIn()
	}
	if err != nil {
		return Visit{}, Standing{}, err
	}
	how := s.stands(ctx, v.Sid, s.atIdp(v.Account))
	if how.Is == Over {
		if err := s.Store.EndSession(ctx, session); err != nil {
			return Visit{}, Standing{}, err
		}
	}
	return v, how, how.refusal(s.LabelOf(v.Account.Idp.Issuer))
}

// Authenticate says who the owner of a session token is.
func (s *Service) Authenticate(ctx context.Context, token string) (Caller, error) {
	if token == "" {
		return Caller{}, pleaseSignIn()
	}
	v, how, err := s.visit(ctx, s.Secrets.HashToken(token))
	if err != nil {
		return Caller{}, err
	}
	if a := s.asThere(v.Account); a != v.Account {
		if err := s.Store.CallAs(ctx, a); err != nil {
			return Caller{}, err
		}
		v.Account = a
	}
	t, connected := s.there()
	c := Caller{
		Account: v.Account, Token: token, since: v.Since, sid: v.Sid, at: s.atIdp(v.Account),
		idp: s.LabelOf(v.Account.Idp.Issuer), connected: connected && t.Issuer == v.Account.Idp.Issuer,
	}
	if !how.Sensitive {
		c.Silent = c.idp
	}
	return c, nil
}

// AskedFor finds somebody by their id at idp, for whom idp itself asks: they have the
// page open there. kernel.NotFound: they have no account here (any more).
func (s *Service) AskedFor(ctx context.Context, sub string) (kernel.Actor, error) {
	t, connected := s.there()
	if !connected {
		return kernel.Actor{}, kernel.Fail(kernel.Unavailable, "KataLab is not connected now")
	}
	a, err := s.Store.ByIdp(ctx, Subject{Issuer: t.Issuer, Sub: sub})
	if err == nil && a.ended(s.Now()) {
		err = kernel.Fail(kernel.NotFound, "this account has ended")
	}
	if err != nil {
		return kernel.Actor{}, err
	}
	return kernel.Actor{ID: a.ID, Admin: a.Admin}, nil
}

// Ends waits until idp says that c does not go on, for calls that stay open, and
// returns what they are told. It returns nil once ctx ends.
func (s *Service) Ends(ctx context.Context, c Caller) error {
	if c.sid == "" && c.at == (Subject{}) {
		<-ctx.Done()
		return nil
	}
	for ctx.Err() == nil {
		var how Standing
		if c.sid != "" {
			how = s.Line.SessionEnds(ctx, c.sid)
		} else {
			how = s.Line.AccountEnds(ctx, c.at.Sub)
		}
		if err := how.refusal(c.idp); err != nil && ctx.Err() == nil {
			return err
		}
	}
	return nil
}

func (s *Service) forget(ctx context.Context, sids ...string) {
	for _, sid := range sids {
		if sid != "" && s.Line != nil {
			s.Line.Forget(ctx, sid)
		}
	}
}

// changed: idp will ask the Roster again.
func (s *Service) changed() {
	if s.Line != nil {
		s.Line.Changed()
	}
}

// CalledAs takes over what somebody is called at idp, which keeps the account. What
// does not fit here stays as it was.
func (a Account) CalledAs(email, name string) Account {
	if email, err := cleanEmail(email); err == nil {
		a.Email = email
	}
	if name := proposedName(Person{Name: name}); name != "" {
		a.Name = name
	}
	return a
}

// asThere is an account with the name and the address that it has at idp, if idp
// keeps it.
func (s *Service) asThere(a Account) Account {
	if a.KeptBy == "" || s.atIdp(a) == (Subject{}) {
		return a
	}
	email, name, known := s.Line.Shown(a.Idp.Sub)
	if !known {
		return a
	}
	return a.CalledAs(email, name)
}

// Roster is what idp asks KataLab for when the two compare.
type Roster struct{ Store Store }

// Linked are all who are connected with somebody there.
func (r Roster) Linked(ctx context.Context, issuer string) ([]string, error) {
	return r.subjects(ctx, issuer, func(Account) bool { return true })
}

// Administrators are those of them who are admins here: they need more than a
// password at idp.
func (r Roster) Administrators(ctx context.Context, issuer string) ([]string, error) {
	return r.subjects(ctx, issuer, func(a Account) bool { return a.Admin })
}

func (r Roster) subjects(ctx context.Context, issuer string, are func(Account) bool) ([]string, error) {
	all, err := r.Store.LinkedWith(ctx, issuer)
	subjects := []string{} // nobody at all is an empty list
	for _, a := range all {
		if are(a) {
			subjects = append(subjects, a.Idp.Sub)
		}
	}
	return subjects, err
}

// KeptHere is how many accounts KataLab keeps itself.
func (r Roster) KeptHere(ctx context.Context) (int, error) { return r.Store.CountKeptHere(ctx) }

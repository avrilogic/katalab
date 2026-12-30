// Package line connects KataLab with idp by one line. The protocol is in idp-kit;
// this only translates.
package line

import (
	"context"
	"encoding/json"
	"errors"
	"log/slog"
	"net/netip"
	"strings"
	"time"

	idpkit "code.jeanavril.com/jean/idp-kit/go"
	"code.jeanavril.com/jean/idp-kit/go/watch"

	"katalab/internal/account"
	"katalab/internal/kernel"
)

// Line implements account.Line.
type Line struct {
	idp   *idpkit.Idp
	watch *watch.Watch
	// line is the one of the configuration, or empty.
	line string
	// label is its name for people; empty: its host.
	label string
}

var _ account.Line = Line{}

func callback(publicURL string) string { return publicURL + "/auth/idp/callback" }

// Usable says whether idp can send people back to KataLab: it needs an address with
// TLS, or one on this machine.
func Usable(publicURL string) error { return idpkit.Usable(callback(publicURL)) }

// Settings of a connection. Text is the line, empty if somebody pastes it later;
// PublicURL is KataLab's own address, Label what people call idp.
type Settings struct{ Text, PublicURL, Version, Label string }

// Stores keep what the kit has to remember: the connection, and what it has heard.
type Stores struct{ Connection, Watch idpkit.KeyStore }

// Open goes on with what is kept, or begins with the line. It does not wait for idp,
// and the connection lives until ctx ends. From then on a sign-in counts only if idp
// has announced it, and whoever is signed out there is out here. gone hears of whoever
// idp has deleted for good, again and again until it returns no error; perhaps before
// Open returns.
func Open(ctx context.Context, s Settings, stores Stores, roster account.Roster, gone func(context.Context, account.Subject) error) (Line, error) {
	idp, err := idpkit.Open(ctx, s.Text, idpkit.About{
		Redirect: callback(s.PublicURL), Software: "katalab", Version: s.Version,
		Accounts: []idpkit.Accounts{idpkit.Link, idpkit.Keep, idpkit.ChangeHere},
	}, stores.Connection, nil)
	if err != nil {
		return Line{}, err
	}
	issuer := func() (string, error) {
		kit := idp.Provider()
		if kit == nil {
			return "", errors.New("KataLab is not connected")
		}
		return kit.Issuer(), nil
	}
	at := func(ask func(context.Context, string) ([]string, error)) func(context.Context) ([]string, error) {
		return func(ctx context.Context) ([]string, error) {
			there, err := issuer()
			if err != nil {
				return nil, err
			}
			return ask(ctx, there)
		}
	}
	w, err := watch.With(ctx, idp, watch.Program{
		Accounts: at(roster.Linked), Administrators: at(roster.Administrators), KeptHere: roster.KeptHere,
		Gone: func(ctx context.Context, sub string) error {
			there, err := issuer()
			if err != nil {
				return err
			}
			return gone(ctx, account.Subject{Issuer: there, Sub: sub})
		},
	}, stores.Watch, nil)
	return Line{idp: idp, watch: w, line: s.Text, label: s.Label}, err
}

var (
	states = map[idpkit.Status]account.ConnectionState{
		idpkit.Off:        account.ConnectionOff,
		idpkit.Connecting: account.ConnectionTrying,
		idpkit.Asking:     account.ConnectionAsking,
		idpkit.Connected:  account.ConnectionMade,
		idpkit.Trouble:    account.ConnectionBroken,
	}
	troubles = map[idpkit.Why]account.Trouble{
		idpkit.Refused:   account.TroubleRefused,
		idpkit.Declined:  account.TroubleDeclined,
		idpkit.OtherHost: account.TroubleOtherHost,
		idpkit.NotIdp:    account.TroubleNotIdp,
		idpkit.NotTaken:  account.TroubleNotTaken,
		idpkit.Elsewhere: account.TroubleElsewhere,
		idpkit.Unknown:   account.TroubleUnknown,
	}
	is = map[watch.Is]account.Is{
		watch.Goes:   account.Goes,
		watch.Rests:  account.Rests,
		watch.Over:   account.Over,
		watch.Closed: account.Closed,
	}
	agreed = map[idpkit.Purpose]account.Wish{
		idpkit.Move:     account.WishMove,
		idpkit.Separate: account.WishTakeBack,
	}
	problems = map[idpkit.Kind]account.Problem{
		idpkit.Cancelled:    account.Cancelled,
		idpkit.Unavailable:  account.Offline,
		idpkit.Invalid:      account.Refused,
		idpkit.SomebodyElse: account.SomebodyElse,
		idpkit.Unconfirmed:  account.Unconfirmed,
		idpkit.NotAllowed:   account.NotAllowed,
		idpkit.Wrong:        account.Wrong,
		idpkit.SlowDown:     account.SlowDown,
		idpkit.NoSession:    account.NoSession,
	}
)

// problem logs the reason, which is not for the page: parts of it come from
// outside.
func problem(err error) error {
	r := (*idpkit.Refusal)(nil)
	if !errors.As(err, &r) {
		return err
	}
	slog.Warn("idp", "kind", string(r.Kind), "reason", r.Reason)
	if p, known := problems[r.Kind]; known {
		return p
	}
	return account.Refused
}

func connection(s idpkit.State) account.Connection {
	return account.Connection{
		State: states[s.Status], Name: s.ClientID, Code: s.Code, Link: s.Link, Trouble: troubles[s.Why], Reason: s.Reason,
	}
}

// Idp is the connection itself, for what else goes over it.
func (l Line) Idp() *idpkit.Idp { return l.idp }

// State is where the connection stands.
func (l Line) State() account.Connection { return connection(l.idp.State()) }

// There is which idp it is, while there is a connection.
func (l Line) There() (account.There, bool) {
	kit := l.idp.Provider()
	if kit == nil {
		return account.There{}, false
	}
	t := account.There{Issuer: kit.Issuer(), Label: l.label}
	if t.Label == "" {
		_, t.Label, _ = strings.Cut(t.Issuer, "://")
	}
	return t, true
}

// Connect takes a line and says how the first try ended.
func (l Line) Connect(ctx context.Context, line string) (account.Connection, error) {
	state, err := l.idp.Connect(ctx, line)
	// It says which part is wrong, and never what stands there.
	if err != nil && strings.HasPrefix(err.Error(), "the line: ") {
		return account.Connection{}, kernel.Fail(kernel.Invalid, "%s", err)
	}
	return connection(state), err
}

// TryAgain does the same with the line of the configuration.
func (l Line) TryAgain(ctx context.Context) (account.Connection, error) {
	return l.Connect(ctx, l.line)
}

func (l Line) kit() (*idpkit.Provider, error) {
	if kit := l.idp.Provider(); kit != nil {
		return kit, nil
	}
	return nil, account.Offline
}

func wish(e account.Errand) idpkit.Wish {
	switch e.Wish {
	case account.WishSignUp:
		return idpkit.SignUp
	case account.WishLink:
		// Whoever sits here now, not whoever signed in there last week.
		return idpkit.Again
	case account.WishMove:
		return idpkit.ToMove(idpkit.Moving{
			Email: e.Moving.Email, Name: e.Moving.Name, Hash: idpkit.Secret(e.Moving.PasswordHash), Administrative: e.Moving.Administrative,
		})
	case account.WishTakeBack:
		return idpkit.ToSeparate(e.Sub)
	}
	return idpkit.SignIn
}

// Begin returns where to send the browser.
func (l Line) Begin(ctx context.Context, e account.Errand) (string, []byte, error) {
	kit, err := l.kit()
	if err != nil {
		return "", nil, err
	}
	address, trip, err := kit.Begin(ctx, wish(e))
	if err != nil {
		return "", nil, problem(err)
	}
	raw, err := json.Marshal(trip)
	return address, raw, err
}

// Finish says who came back.
func (l Line) Finish(ctx context.Context, trip []byte, answer string) (account.Person, error) {
	kit, err := l.kit()
	if err != nil {
		return account.Person{}, err
	}
	var t idpkit.Trip
	if err := json.Unmarshal(trip, &t); err != nil {
		return account.Person{}, err
	}
	who, err := kit.Finish(ctx, t, answer)
	if err != nil {
		return account.Person{}, problem(err)
	}
	return l.confirmed(ctx, t, who)
}

// confirmed waits until idp has told KataLab itself who signed in. Only then its
// session counts.
func (l Line) confirmed(ctx context.Context, t idpkit.Trip, who idpkit.Person) (account.Person, error) {
	if err := l.watch.Confirm(ctx, t, who); err != nil {
		return account.Person{}, problem(err)
	}
	return account.Person{
		Subject: account.Subject{Issuer: who.Issuer, Sub: who.Subject}, Email: who.Email, Name: who.Name,
		Sid: who.Session, Agreed: agreed[who.Purpose],
	}, nil
}

func from(address string) netip.Addr {
	a, _ := netip.ParseAddr(address) // the zero one: not known
	return a
}

// SignIn asks idp about an address and a password that somebody typed here.
func (l Line) SignIn(ctx context.Context, t account.Typing) (account.Typed, error) {
	kit, err := l.kit()
	if err != nil {
		return account.Typed{}, err
	}
	typed, err := kit.SignInHere(ctx, idpkit.Typing{
		Address: t.Email, Password: idpkit.NewPassword(t.Password), From: from(t.Address), UserAgent: t.Agent,
	})
	if err != nil {
		return account.Typed{}, problem(err)
	}
	if typed.Person == nil {
		trip, err := json.Marshal(typed.Trip)
		return account.Typed{Address: typed.Address, Trip: trip}, err
	}
	who, err := l.confirmed(ctx, typed.Trip, *typed.Person)
	return account.Typed{Who: who}, err
}

// ChangePassword changes the password there, or says where they do it.
func (l Line) ChangePassword(ctx context.Context, c account.Change) (string, error) {
	kit, err := l.kit()
	if err != nil {
		return "", err
	}
	there, err := kit.ChangePassword(ctx, idpkit.Change{
		Session: c.Sid, Current: idpkit.NewPassword(c.Current), New: idpkit.NewPassword(c.Next), From: from(c.Address),
	})
	if r := (*idpkit.Refusal)(nil); errors.As(err, &r) && r.Kind == idpkit.Weak {
		if r.Tell == "" {
			r.Tell = "This password is too easy to guess."
		}
		return "", kernel.Fail(kernel.Invalid, "%s", r.Tell)
	}
	if err != nil {
		return "", problem(err)
	}
	return there, nil
}

func standing(s watch.Standing) account.Standing {
	return account.Standing{Is: is[s.Is], Sensitive: s.Sensitive}
}

// Session says how a session at idp stands.
func (l Line) Session(ctx context.Context, sid string) account.Standing {
	return standing(l.watch.Session(ctx, sid))
}

// Account says how somebody stands whose session here does not hang on one there. If
// KataLab never was connected there is nobody to ask: their connection is from the
// time when a client was configured by hand.
func (l Line) Account(ctx context.Context, sub string) account.Standing {
	if l.never() {
		return account.Standing{Is: account.Goes, Sensitive: true}
	}
	return standing(l.watch.Account(ctx, sub))
}

func (l Line) never() bool {
	s := l.watch.State()
	return !s.Connected && s.FreshAt == 0
}

// SessionEnds waits until a session at idp does not go on.
func (l Line) SessionEnds(ctx context.Context, sid string) account.Standing {
	return standing(l.watch.SessionEnds(ctx, sid))
}

// AccountEnds waits until an account at idp does not go on.
func (l Line) AccountEnds(ctx context.Context, sub string) account.Standing {
	if l.never() {
		<-ctx.Done()
		return account.Standing{Is: account.Goes, Sensitive: true}
	}
	return standing(l.watch.AccountEnds(ctx, sub))
}

// Shown is what somebody is called there. An address that is not confirmed is none.
func (l Line) Shown(sub string) (email, name string, known bool) {
	c := l.watch.Claims(sub)
	if c == nil {
		return "", "", false
	}
	if c.EmailVerified {
		email = c.Email
	}
	return email, c.Name, true
}

// signInsFor is how long after idp was heard a new sign-in counts; the kit holds to
// it, and this is only for the words.
const signInsFor = time.Minute

// Heard says whether idp was heard within the last minute.
func (l Line) Heard() bool {
	s := l.watch.State()
	return s.Connected && time.Since(time.Unix(s.FreshAt, 0)) <= signInsFor
}

// Forget says that nothing hangs on a session there any more. If that cannot be
// written, idp ends it by itself one day.
func (l Line) Forget(ctx context.Context, sid string) {
	if err := l.watch.Forget(context.WithoutCancel(ctx), sid); err != nil {
		slog.Warn("a session at idp goes on, though it has ended here", "err", err)
	}
}

// Changed lets the two compare within a second or two.
func (l Line) Changed() { l.watch.Changed() }

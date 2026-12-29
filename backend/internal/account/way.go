package account

import (
	"context"
	"errors"
	"slices"
	"strings"
	"time"
	"unicode/utf8"
	"uuid"

	"katalab/internal/kernel"
)

// To idp and back, over a connection by a line (docu/architecture.md, "Connected by
// one line"). A client that is configured by hand goes the way of idp.go instead.

const (
	// WayLength is how long a way to idp and back may take, and how long a page may
	// ask somebody who came back.
	WayLength = 15 * time.Minute
	// maxBegun is how many of them one network address may begin in that time.
	maxBegun = 60
	// lately is how long a sign-in counts for who has no password here.
	lately = 15 * time.Minute
)

// Person is somebody who came back from idp. Issuer and Sub together are the
// person; the address is not, for it can change hands.
type Person struct {
	Subject
	// Email is empty unless idp has confirmed it.
	Email string
	Name  string
	// Sid is the session at idp that this sign-in belongs to.
	Sid string
	// Agreed is what they said yes to there beyond signing in: WishMove or
	// WishTakeBack; or empty.
	Agreed Wish
}

// Wish is what somebody wants at idp.
type Wish string

const (
	WishSignIn Wish = "sign_in"
	WishSignUp Wish = "sign_up"
	// The others are for somebody who is signed in here. WishLink: to connect the
	// account with who they are there.
	WishLink Wish = "link"
	// WishMove: to let idp keep the account from now on.
	WishMove Wish = "move"
	// WishTakeBack: to keep it here again.
	WishTakeBack Wish = "take_back"
)

// signedIn: only somebody who is signed in here can want it.
func (w Wish) signedIn() bool { return w != WishSignIn && w != WishSignUp }

// Errand is what somebody is sent to idp for.
type Errand struct {
	Wish Wish
	// Sub is who has to come back, for WishTakeBack.
	Sub string
	// Moving is the account, for WishMove.
	Moving Moving
}

// Way is a browser on its way to idp and back. It is found by the hash of a cookie,
// waits in the database so that a new version of KataLab does not end it, and is
// good for one return.
type Way struct {
	TokenHash []byte
	Wish      Wish
	// AccountID and SessionHash are for whoever is signed in: whose account, and
	// the session that began it.
	AccountID   uuid.UUID
	SessionHash []byte
	// Next is the path to go to afterwards.
	Next string
	// Trip belongs to the Line.
	Trip []byte
	// Person is set once they are back and a page asks them something.
	Person    *Person
	ExpiresAt time.Time
}

// Typing is what somebody typed here whose account idp may keep.
type Typing struct {
	Email, Password string
	// Client is their network, for the throttle here.
	Client string
	// Address is where they are in it, and Agent what their browser says it is: idp
	// counts wrong passwords by the first and shows them the second.
	Address, Agent string
}

// Typed is what idp says to it: either who it is, or that they go on at Address.
type Typed struct {
	Who     Person
	Address string
	// Trip belongs to Address, as after Line.Begin.
	Trip []byte
}

// Change is a new password for an account that idp keeps.
type Change struct {
	// Sid is the session at idp in which they do it. It goes on, and no other does.
	Sid           string
	Current, Next string
	// Address is where they are in the network.
	Address string
}

// Problem is why something led nowhere at idp. The page has the words for it
// (webui/src/lib/idp.ts): a text in the address would let every link show anything
// on the sign-in page.
type Problem string

const (
	// Cancelled, Offline and Refused: they turned back, idp cannot be used right
	// now, its answer does not hold.
	Cancelled Problem = "cancelled"
	Offline   Problem = "offline"
	Refused   Problem = "refused"
	// Interrupted: nothing is known of this way, or not any more.
	Interrupted Problem = "interrupted"
	// SignedOut: the session that began it has ended, or is not the one of this
	// browser.
	SignedOut Problem = "signed_out"
	// Taken: the person is connected with another account here.
	Taken Problem = "taken"
	// Already: the account is connected with another person there.
	Already Problem = "connected"
	// SomebodyElse: not who had to come back.
	SomebodyElse Problem = "somebody_else"
	// Unconfirmed: idp did not tell KataLab itself of the sign-in.
	Unconfirmed Problem = "unconfirmed"
	// NotAllowed: idp does not offer this, or not to KataLab.
	NotAllowed Problem = "not_allowed"

	// Wrong and SlowDown are for passwords that are typed here, NoSession for
	// changing one: idp does not know the session any more.
	Wrong     Problem = "wrong"
	SlowDown  Problem = "slow_down"
	NoSession Problem = "no_session"
)

func (p Problem) Error() string { return "the way to idp ended: " + string(p) }

// Opening says whether somebody from idp may open an account.
type Opening int

const (
	OpeningAllowed Opening = iota + 1
	// OpeningTaken: their address has an account that is kept here, which is theirs
	// to connect and nobody's to take over.
	OpeningTaken
	OpeningNoAddress
	// OpeningClosed: registration is switched off.
	OpeningClosed
)

func judgeOpening(email string, taken, registration bool) Opening {
	switch {
	case email == "":
		return OpeningNoAddress
	case taken:
		return OpeningTaken
	case !registration:
		return OpeningClosed
	}
	return OpeningAllowed
}

// facts are what is known here about somebody who came back.
type facts struct {
	// linked: an account here is connected with them; mine: it is the one that
	// began this.
	linked, mine bool
	// other: the one that began this is connected with somebody else.
	other bool
	// mayOpen: they may open an account.
	mayOpen bool
	// agreed: they said yes there to what they went for.
	agreed bool
}

// step is what follows from coming back.
type step int

const (
	stepEnter    step = iota + 1 // sign in to the connected account
	stepOpen                     // open an account, connect it, sign in
	stepAsk                      // a newcomer: the page asks
	stepLink                     // connect
	stepNothing                  // is connected already, which is fine
	stepTaken                    // refuse: Taken
	stepAlready                  // refuse: Already
	stepMove                     // hand the account over
	stepTakeBack                 // ask for a password for here
	stepOther                    // refuse: SomebodyElse
	stepRefuse                   // refuse: Refused
)

// judge is the one rule for everybody who comes back. It never looks at the
// address: the same address is not the same person.
func judge(w Wish, f facts) step {
	switch {
	case w == WishTakeBack && !f.mine:
		return stepOther
	case (w == WishTakeBack || w == WishMove) && !f.agreed:
		return stepRefuse
	case w == WishTakeBack:
		return stepTakeBack
	case w.signedIn() && f.linked && !f.mine:
		return stepTaken
	case w.signedIn() && f.other:
		return stepAlready
	case w == WishMove:
		return stepMove
	case w == WishLink && f.mine:
		return stepNothing
	case w == WishLink:
		return stepLink
	case f.linked:
		return stepEnter
	case w == WishSignUp && f.mayOpen:
		return stepOpen
	}
	return stepAsk
}

// proposedName is what an account is called whose owner was not asked.
func proposedName(who Person) string {
	name := strings.TrimSpace(who.Name)
	if name == "" {
		name, _, _ = strings.Cut(who.Email, "@")
	}
	if utf8.RuneCountInString(name) > maxName {
		name = strings.TrimSpace(string([]rune(name)[:maxName]))
	}
	return name
}

func noIdp() error {
	return kernel.Fail(kernel.Precondition, "KataLab is not connected with an identity service")
}

// confirm asks somebody who is signed in for the password again, before something
// that a stolen session must not do. Without a password here they have to have
// signed in lately.
func (s *Service) confirm(c Caller, password, client string) error {
	if c.Account.PasswordHash == "" {
		if s.Now().Sub(c.since) < lately {
			return nil
		}
		return kernel.Fail(kernel.Precondition, "sign out and in again first; after that you have 15 minutes")
	}
	key := c.Account.Email + " " + client
	if s.throttle.Blocked(key, s.Now()) {
		return manyFailed()
	}
	if !s.Secrets.VerifyPassword(c.Account.PasswordHash, password) {
		s.throttle.Failed(key, s.Now())
		return kernel.Fail(kernel.Invalid, "the password is wrong")
	}
	s.throttle.Succeeded(key)
	return nil
}

// BeginWay starts signing in, or up, at idp. It returns where the browser goes and
// the token of the way, for a cookie.
func (s *Service) BeginWay(ctx context.Context, signUp bool, next, client string) (address, token string, err error) {
	w := Way{Wish: WishSignIn, Next: next}
	if signUp {
		w.Wish = WishSignUp
	}
	return s.begin(ctx, w, Errand{}, client)
}

// BeginLink starts connecting an account that stays here. It asks for the password
// again: a stolen session must not open a second door.
func (s *Service) BeginLink(ctx context.Context, c Caller, password, client string) (address, token string, err error) {
	if _, connected := s.there(); !connected {
		return "", "", noIdp()
	}
	if err := c.Account.passing(); err != nil {
		return "", "", err
	}
	if c.Account.Idp != (Subject{}) {
		return "", "", ErrIdpConnected
	}
	if err := s.confirm(c, password, client); err != nil {
		return "", "", err
	}
	w := Way{Wish: WishLink, AccountID: c.Account.ID, SessionHash: s.Secrets.HashToken(c.Token), Next: "/account?done=connected"}
	return s.begin(ctx, w, Errand{}, client)
}

func (s *Service) begin(ctx context.Context, w Way, e Errand, client string) (address, token string, err error) {
	t, connected := s.there()
	if !connected {
		return "", "", noIdp()
	}
	if !s.begun.Take(client, s.Now()) {
		return "", "", kernel.Fail(kernel.Exhausted, "too many sign-ins were begun from here; try again in a few minutes")
	}
	e.Wish = w.Wish
	address, w.Trip, err = s.Line.Begin(ctx, e)
	if errors.Is(err, NotAllowed) {
		return "", "", kernel.Fail(kernel.Precondition, "%s does not offer this to KataLab; ask whoever looks after it", t.Label)
	}
	if problem := Problem(""); errors.As(err, &problem) {
		return "", "", kernel.Fail(kernel.Unavailable, "%s does not answer; try again later", t.Label)
	}
	if err != nil {
		return "", "", err
	}
	token, err = s.keep(ctx, w)
	return address, token, err
}

// keep stores a way under a new token.
func (s *Service) keep(ctx context.Context, w Way) (token string, err error) {
	token = s.Secrets.NewToken()
	w.TokenHash, w.ExpiresAt = s.Secrets.HashToken(token), s.Now().Add(WayLength)
	return token, s.Store.KeepWay(ctx, w, s.Now())
}

// doneWith forgets a way that has led somewhere.
func (s *Service) doneWith(ctx context.Context, w Way) error {
	_, err := s.Store.TakeWay(ctx, w.TokenHash, s.Now())
	if kernel.Is(err, kernel.NotFound) {
		return nil
	}
	return err
}

// Arrival is how coming back from idp ended: with one of Session, Newcomer,
// TakeBack and Problem, or with none of them, and it is done.
type Arrival struct {
	Wish Wish
	// Next is the path to go to.
	Next string
	// Session is the token of a new session, and Account whose it is.
	Session string
	Account Account
	// Newcomer is the token of a way that waits for what they decide, TakeBack the
	// one of a way that waits for a password for here.
	Newcomer, TakeBack string
	Problem            Problem
}

// Arrive takes in a browser that comes back from idp: token is the cookie of its
// way, session the one of its session, if there is one, and answer the query it
// brings.
func (s *Service) Arrive(ctx context.Context, token, session, answer string) (Arrival, error) {
	w, err := s.Store.TakeWay(ctx, s.Secrets.HashToken(token), s.Now())
	if err != nil && !kernel.Is(err, kernel.NotFound) {
		return Arrival{}, err
	}
	if err != nil || s.Line == nil || w.Person != nil {
		return Arrival{Wish: WishSignIn, Problem: Interrupted}, nil
	}
	end := Arrival{Wish: w.Wish, Next: w.Next}
	who, err := s.Line.Finish(ctx, w.Trip, answer)
	if err == nil {
		err = s.arrived(ctx, w, who, s.Secrets.HashToken(session), &end)
	}
	if problem := Problem(""); errors.As(err, &problem) {
		end.Problem = problem
		return end, nil
	}
	return end, err
}

// began finds the session that somebody began this way with. It has to be the one of
// the browser that came back: a link that somebody else sent leads nowhere.
func (s *Service) began(ctx context.Context, w Way, session []byte) (Visit, error) {
	if !slices.Equal(w.SessionHash, session) {
		return Visit{}, SignedOut
	}
	v, _, err := s.visit(ctx, session)
	if e := (*kernel.Error)(nil); errors.As(err, &e) || err == nil && v.Account.ID != w.AccountID {
		return Visit{}, SignedOut // it may have ended while they were away
	}
	return v, err
}

func (s *Service) arrived(ctx context.Context, w Way, who Person, session []byte, end *Arrival) (err error) {
	// One session of idp's begins with each way there. Unless one hangs on it here,
	// it shall not go on.
	hangs := false
	defer func() {
		if !hangs {
			s.forget(ctx, who.Sid)
		}
	}()

	who.Email, _ = cleanEmail(who.Email)
	here, err := s.Store.ByIdp(ctx, who.Subject)
	if err != nil && !kernel.Is(err, kernel.NotFound) {
		return err
	}
	f := facts{linked: err == nil, mine: err == nil && here.ID == w.AccountID, agreed: w.Wish == who.Agreed}
	var v Visit
	switch {
	case w.Wish.signedIn():
		if v, err = s.began(ctx, w, session); err != nil {
			return err
		}
		f.other = !f.linked && v.Account.Idp != (Subject{})
	case !f.linked:
		opening, err := s.opening(ctx, who)
		if err != nil {
			return err
		}
		f.mayOpen = opening == OpeningAllowed
	}

	switch judge(w.Wish, f) {
	case stepEnter:
		if now := here.CalledAs(who.Email, who.Name); here.KeptBy != "" && now != here {
			if err := s.Store.CallAs(ctx, now); err != nil {
				return err
			}
			here = now
		}
		end.Account, end.Session, err = s.start(ctx, here, who.Sid)
		hangs = err == nil
		return err
	case stepOpen:
		end.Account, end.Session, err = s.open(ctx, who)
		hangs = err == nil
		return err
	case stepAsk:
		w.Person, w.Trip = &who, []byte("{}")
		end.Newcomer, err = s.keep(ctx, w)
		hangs = err == nil
		return err
	case stepLink:
		err := s.Store.LinkIdp(ctx, w.AccountID, who.Subject, nil)
		if kernel.Is(err, kernel.Exists) {
			return Taken
		}
		if err != nil {
			return err
		}
		s.changed()
		s.tell(ctx, Happened{What: Connected, Account: v.Account, Provider: s.called(who.Subject)})
		return nil
	case stepMove:
		ended, err := s.Store.HandOver(ctx, w.AccountID, who, session)
		if kernel.Is(err, kernel.Exists) {
			return Taken
		}
		if hangs = err == nil; hangs {
			s.forget(ctx, append(ended, v.Sid)...)
			s.changed()
		}
		return err
	case stepTakeBack:
		w.Person, w.Trip = &who, []byte("{}")
		end.TakeBack, err = s.keep(ctx, w)
		return err
	case stepTaken:
		return Taken
	case stepAlready:
		return Already
	case stepOther:
		return SomebodyElse
	case stepRefuse:
		return Refused
	}
	return nil
}

// opening says whether who may open an account. Only accounts that are kept here
// count: at idp two people can swap their addresses.
func (s *Service) opening(ctx context.Context, who Person) (Opening, error) {
	taken := false
	if who.Email != "" {
		same, err := s.with(ctx, who.Email)
		if err != nil {
			return 0, err
		}
		_, taken = keptHere(same)
	}
	return judgeOpening(who.Email, taken, s.Options.Registration), nil
}

// open makes an account for who, signed in. idp keeps it from its first moment:
// they never had a password here, and need none.
func (s *Service) open(ctx context.Context, who Person) (Account, string, error) {
	opening, err := s.opening(ctx, who)
	if err != nil {
		return Account{}, "", err
	}
	switch opening {
	case OpeningTaken:
		return Account{}, "", kernel.Fail(kernel.Exists, "there is already an account for %s; connect it instead", who.Email)
	case OpeningNoAddress:
		return Account{}, "", kernel.Fail(kernel.Precondition, "an account needs an e-mail address that is confirmed")
	case OpeningClosed:
		return Account{}, "", ErrClosed
	}
	a := Account{
		ID: s.NewID(), Email: who.Email, Name: proposedName(who), Idp: who.Subject, KeptBy: who.Issuer, CreatedAt: s.Now(),
	}
	token := s.Secrets.NewToken()
	if err := s.Store.Join(ctx, a, s.session(a, token, who.Sid)); err != nil {
		return Account{}, "", err
	}
	s.changed()
	s.tell(ctx, Happened{What: Opened, Account: a})
	return a, token, nil
}

// newcomer finds the way that waits for an answer.
func (s *Service) newcomer(ctx context.Context, token string) (Way, error) {
	w, err := s.Store.WayByToken(ctx, s.Secrets.HashToken(token), s.Now())
	if err != nil && !kernel.Is(err, kernel.NotFound) {
		return Way{}, err
	}
	if err != nil || s.Line == nil || w.Person == nil || w.Wish.signedIn() {
		return Way{}, kernel.Fail(kernel.NotFound, "this has expired; begin signing in again")
	}
	return w, nil
}

// Newcomer says who came back from idp, is connected with no account here, and is
// asked what to do.
func (s *Service) Newcomer(ctx context.Context, token string) (Person, Opening, error) {
	w, err := s.newcomer(ctx, token)
	if err != nil {
		return Person{}, 0, err
	}
	who := *w.Person
	who.Name = proposedName(who)
	opening, err := s.opening(ctx, who)
	return who, opening, err
}

// JoinAsNewcomer opens an account for a newcomer. It returns the session's token and
// the path to go to.
func (s *Service) JoinAsNewcomer(ctx context.Context, token string) (a Account, session, next string, err error) {
	w, err := s.newcomer(ctx, token)
	if err != nil {
		return Account{}, "", "", err
	}
	if a, session, err = s.open(ctx, *w.Person); err != nil {
		return Account{}, "", "", err
	}
	return a, session, w.Next, s.doneWith(ctx, w)
}

// LinkNewcomer connects a newcomer with the account they have here, whose password
// they know. Wrong ones count like at every sign-in.
func (s *Service) LinkNewcomer(ctx context.Context, token, email, password, client string) (a Account, session, next string, err error) {
	w, err := s.newcomer(ctx, token)
	if err != nil {
		return Account{}, "", "", err
	}
	t := Typing{Email: email, Password: password, Client: client}.clean()
	a, how, err := s.typed(ctx, t)
	if err != nil {
		return Account{}, "", "", err
	}
	if how != typedRight {
		if how == typedUnknown {
			s.unknown(t)
		}
		return Account{}, "", "", wrongPassword()
	}
	if err := a.passing(); err != nil {
		return Account{}, "", "", err
	}
	session = s.Secrets.NewToken()
	v := s.session(a, session, w.Person.Sid)
	err = s.Store.LinkIdp(ctx, a.ID, w.Person.Subject, &v)
	if kernel.Is(err, kernel.Exists) {
		return Account{}, "", "", kernel.Fail(kernel.Exists, "this account is connected with somebody else; sign in with your password and disconnect it first")
	}
	if err != nil {
		return Account{}, "", "", err
	}
	a.Idp = w.Person.Subject
	s.changed()
	s.tell(ctx, Happened{What: Connected, Account: a, Provider: s.called(a.Idp)})
	return a, session, w.Next, s.doneWith(ctx, w)
}

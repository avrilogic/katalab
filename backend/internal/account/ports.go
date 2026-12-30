package account

import (
	"context"
	"time"
	"uuid"
)

// Store keeps accounts and sessions. Every method is one transaction.
type Store interface {
	// Insert adds an account; kernel.Exists if another one that is kept here has
	// the e-mail. It removes accounts that have ended.
	Insert(ctx context.Context, a Account) error
	// ByEmail returns all with this address: one at most is kept here.
	ByEmail(ctx context.Context, email string) ([]Account, error)
	// BySession returns kernel.NotFound if there is none. An expired one is none.
	BySession(ctx context.Context, tokenHash []byte, now time.Time) (Visit, error)
	List(ctx context.Context) ([]Account, error)
	// ByID returns kernel.NotFound if there is none.
	ByID(ctx context.Context, id uuid.UUID) (Account, error)
	// StartSession stores a session. It forgets expired ones, and removes accounts
	// that have ended.
	StartSession(ctx context.Context, s Session) error
	EndSession(ctx context.Context, tokenHash []byte) error
	// SetPassword stores the hash and ends every session except keep. Like all that
	// end sessions it returns those at idp that they hung on.
	SetPassword(ctx context.Context, id uuid.UUID, hash string, keep []byte) (ended []string, err error)
	// ByGoogle returns kernel.NotFound if there is none.
	ByGoogle(ctx context.Context, sub string) (Account, error)
	LinkGoogle(ctx context.Context, id uuid.UUID, sub string) error
	// UnlinkGoogle forgets the Google identity and ends every session.
	UnlinkGoogle(ctx context.Context, id uuid.UUID) (ended []string, err error)
	// ByIdp returns kernel.NotFound if there is none.
	ByIdp(ctx context.Context, who Subject) (Account, error)
	// LinkIdp connects an account and starts a session (if any); kernel.Exists if one
	// of the two is connected already.
	LinkIdp(ctx context.Context, id uuid.UUID, who Subject, s *Session) error
	// UnlinkIdp forgets the identity and ends every session except keep, which hangs
	// on nothing at idp any more.
	UnlinkIdp(ctx context.Context, id uuid.UUID, keep []byte) (ended []string, err error)
	// LinkedWith returns all who are connected with somebody at an issuer.
	LinkedWith(ctx context.Context, issuer string) ([]Account, error)
	// OtherAdmins counts those beside id whose account goes on: it does not end by
	// itself and is not held.
	OtherAdmins(ctx context.Context, id uuid.UUID) (int, error)
	// Delete removes the account with sessions, links, mails and everything that
	// hangs on it. gone, unless it is zero, counts for Departures.
	Delete(ctx context.Context, a Account, gone time.Time) (ended []string, err error)

	// ForgetWaysOf forgets who came back from idp and is asked something.
	ForgetWaysOf(ctx context.Context, who Subject) error
	// Separate forgets the identity of who and ends the sessions that hang on it;
	// kernel.NotFound if there is none.
	Separate(ctx context.Context, who Subject) error
	// Hold lets an account wait for the yes of an admin.
	Hold(ctx context.Context, id uuid.UUID, now time.Time) error
	// Departures counts those gone after since, and forgets the older ones.
	Departures(ctx context.Context, since time.Time) (Departures, error)

	// Join adds an account and starts its first session; kernel.Exists if its
	// identity is connected already.
	Join(ctx context.Context, a Account, s Session) error
	// CallAs stores what an account is called.
	CallAs(ctx context.Context, a Account) error
	// HandOver lets idp keep an account from now on: its password is deleted, it is
	// connected with who, and every session except keep ends, which hangs on the one
	// at idp from now on. kernel.Exists if one of the two is connected with somebody
	// else, kernel.Conflict if it is not kept here any more.
	HandOver(ctx context.Context, id uuid.UUID, who Person, keep []byte) (ended []string, err error)
	// TakeBack is the opposite: the password counts, the connection is gone, and keep
	// hangs on nothing. kernel.Exists if an account that is kept here has the
	// address, kernel.Conflict if somebody was faster.
	TakeBack(ctx context.Context, a Account, hash string, keep []byte) (ended []string, err error)
	// ForgetIdp removes the connection with idp and the sessions that began there.
	ForgetIdp(ctx context.Context) error
	// CountKeptHere is how many accounts nobody else keeps.
	CountKeptHere(ctx context.Context) (int, error)
	// KeepWay stores a way to idp and forgets expired ones.
	KeepWay(ctx context.Context, w Way, now time.Time) error
	// WayByToken and TakeWay return kernel.NotFound if there is none. TakeWay also
	// removes it: of two callers one gets it.
	WayByToken(ctx context.Context, tokenHash []byte, now time.Time) (Way, error)
	TakeWay(ctx context.Context, tokenHash []byte, now time.Time) (Way, error)
	// PutLink stores a link and forgets expired ones; TakeLink returns and
	// removes it, kernel.NotFound if it is expired, used or unknown.
	PutLink(ctx context.Context, l Link, now time.Time) error
	TakeLink(ctx context.Context, tokenHash []byte, p Purpose, now time.Time) (Link, error)
	// PutGuest remembers a browser and forgets those not seen since before.
	PutGuest(ctx context.Context, id uuid.UUID, tokenHash []byte, now, before time.Time) error
	Guest(ctx context.Context, tokenHash []byte, now, before time.Time) (uuid.UUID, error)
}

// Says is what a letter is about.
type Says int

const (
	// ConfirmAddress and ChoosePassword have a link that does it.
	ConfirmAddress Says = iota + 1
	ChoosePassword
	// AccountExists is for who registers with an address that has an account.
	AccountExists
	// PasswordElsewhere and NoAccount are for who asked for a new password.
	PasswordElsewhere
	NoAccount
	// CodeForGoogle and CodeForIdp have a code for the browser that began.
	CodeForGoogle
	CodeForIdp
	// GoogleConnected has a link that undoes it.
	GoogleConnected
)

// Letter is a mail that somebody waits for, or that opens something. What it says is
// known to who sends it.
type Letter struct {
	Says Says
	To   string
	// Link is where it leads.
	Link string
	Code string
	// Idp is what people call the identity service it is about.
	Idp string
}

// Mailer sends letters. It returns when the mail server has taken it, and writes nothing
// down.
type Mailer interface {
	Send(ctx context.Context, l Letter) error
}

// Attempt belongs to one try to sign in with another provider. The browser
// keeps it in a cookie until it comes back.
type Attempt struct{ State, Nonce, Verifier string }

// Google signs people in at Google.
type Google interface {
	// Begin returns the address to send the browser to.
	Begin(ctx context.Context) (url string, a Attempt, err error)
	// Finish checks what the browser brought back.
	Finish(ctx context.Context, a Attempt, state, code string) (Identity, error)
}

// Idp signs people in at the operator's own identity provider, whose client is
// configured by hand.
type Idp interface {
	// Begin returns the address to send the browser to. again: the person signs
	// in there anew, even if the browser is signed in.
	Begin(ctx context.Context, again bool) (url string, a Attempt, err error)
	// Finish checks the answer the browser brought back, except its state.
	Finish(ctx context.Context, a Attempt, answer Answer) (Subject, error)
}

// Line is idp, connected with KataLab by one line: it can keep accounts, and says
// how their sessions stand. What goes wrong there is a Problem.
type Line interface {
	State() Connection
	// There is which idp it is; false while there is no connection.
	There() (There, bool)
	// Connect takes a line and returns how the first try ended; kernel.Invalid if it
	// cannot be read. An older connection goes on until the new one stands.
	Connect(ctx context.Context, line string) (Connection, error)
	// TryAgain is Connect with the line of the configuration.
	TryAgain(ctx context.Context) (Connection, error)

	// Begin returns where to send the browser and what Finish needs to know again, as
	// JSON.
	Begin(ctx context.Context, e Errand) (address string, trip []byte, err error)
	// Finish says who came back with this answer, the query of the callback. It waits
	// until idp has told KataLab itself of the sign-in.
	Finish(ctx context.Context, trip []byte, answer string) (Person, error)
	// SignIn asks whether these are the address and the password of somebody there.
	SignIn(ctx context.Context, t Typing) (Typed, error)
	// ChangePassword changes it there. If it returns an address, nothing is changed:
	// they do it on idp's own page.
	ChangePassword(ctx context.Context, c Change) (address string, err error)

	// The rest answers from memory. Session says how a session at idp stands, and
	// Account the same for somebody whose session here does not hang on one.
	Session(ctx context.Context, sid string) Standing
	Account(ctx context.Context, sub string) Standing
	// SessionEnds and AccountEnds wait until it does not go on, or until ctx ends.
	SessionEnds(ctx context.Context, sid string) Standing
	AccountEnds(ctx context.Context, sub string) Standing
	// Shown is what somebody is called there; false: not heard yet.
	Shown(sub string) (email, name string, known bool)
	// Heard: idp was heard lately enough to sign somebody in.
	Heard() bool
	// Forget says that nothing hangs on this session at idp any more.
	Forget(ctx context.Context, sid string)
	// Changed says that a Roster says something else than before.
	Changed()
}

// Secrets makes and checks what must not be guessable. It is a port because
// it needs randomness and a slow hash from outside the standard library.
type Secrets interface {
	HashPassword(password string) string
	VerifyPassword(hash, password string) bool
	// NewPassword returns a first password to hand over.
	NewPassword() string
	// NewToken returns a session token; HashToken is what the store keeps.
	NewToken() string
	HashToken(token string) []byte
	// NewCode returns ten letters and digits for a person to type in.
	NewCode() string
}

package account

import (
	"context"
	"time"
	"uuid"
)

// Store keeps accounts and sessions. Every method is one transaction.
type Store interface {
	// Insert adds an account; kernel.Exists if the e-mail is taken.
	Insert(ctx context.Context, a Account) error
	// ByEmail and BySession return kernel.NotFound if there is none. An
	// expired session is none.
	ByEmail(ctx context.Context, email string) (Account, error)
	BySession(ctx context.Context, tokenHash []byte, now time.Time) (Account, error)
	List(ctx context.Context) ([]Account, error)
	// StartSession stores a session and forgets expired ones.
	StartSession(ctx context.Context, s Session) error
	EndSession(ctx context.Context, tokenHash []byte) error
	// SetPassword stores the hash and ends every session except keep.
	SetPassword(ctx context.Context, id uuid.UUID, hash string, keep []byte) error
	// ByGoogle returns kernel.NotFound if there is none.
	ByGoogle(ctx context.Context, sub string) (Account, error)
	LinkGoogle(ctx context.Context, id uuid.UUID, sub string) error
	// UnlinkGoogle forgets the Google identity and ends every session.
	UnlinkGoogle(ctx context.Context, id uuid.UUID) error
	// ByIdp returns kernel.NotFound if there is none.
	ByIdp(ctx context.Context, who Subject) (Account, error)
	LinkIdp(ctx context.Context, id uuid.UUID, who Subject) error
	// UnlinkIdp forgets the identity and ends every session except keep.
	UnlinkIdp(ctx context.Context, id uuid.UUID, keep []byte) error
	Admins(ctx context.Context) (int, error)
	// Delete removes the account with sessions, links and everything that
	// hangs on it.
	Delete(ctx context.Context, a Account) error
	// PutLink stores a link and forgets expired ones; TakeLink returns and
	// removes it, kernel.NotFound if it is expired, used or unknown.
	PutLink(ctx context.Context, l Link, now time.Time) error
	TakeLink(ctx context.Context, tokenHash []byte, p Purpose, now time.Time) (Link, error)
	// PutGuest remembers a browser and forgets those not seen since before.
	PutGuest(ctx context.Context, id uuid.UUID, tokenHash []byte, now, before time.Time) error
	Guest(ctx context.Context, tokenHash []byte, now, before time.Time) (uuid.UUID, error)
}

// Mail is a plain text to one person.
type Mail struct{ To, Subject, Text string }

// Mailer sends mails. It returns when the mail server has taken it.
type Mailer interface {
	Send(ctx context.Context, m Mail) error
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

// Idp signs people in at the operator's own identity provider.
type Idp interface {
	// Begin returns the address to send the browser to. again: the person signs
	// in there anew, even if the browser is signed in.
	Begin(ctx context.Context, again bool) (url string, a Attempt, err error)
	// Finish checks the answer the browser brought back, except its state.
	Finish(ctx context.Context, a Attempt, answer Answer) (Subject, error)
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

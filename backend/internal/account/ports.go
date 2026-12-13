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
}

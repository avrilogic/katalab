// Package account signs people in: accounts, passwords, sessions. This
// package is the core; SQL and protobuf live in the packages below it.
//
// An account has no states, so there is no aggregate here, only use cases
// and a store (constitution, principle II).
package account

import (
	"net/mail"
	"strings"
	"time"
	"unicode/utf8"
	"uuid"

	"katalab/internal/kernel"
)

const (
	// MinPassword is the shortest password a person may choose.
	MinPassword = 12
	maxPassword = 200
	maxEmail    = 254
	maxName     = 80

	// SessionLength is how long a browser stays signed in.
	SessionLength = 30 * 24 * time.Hour
)

// Account is a person who can sign in.
type Account struct {
	ID           uuid.UUID
	Email        string
	Name         string
	PasswordHash string
	Admin        bool
	CreatedAt    time.Time
}

// Session is a signed-in browser. Only the hash of its token is stored.
type Session struct {
	TokenHash []byte
	AccountID uuid.UUID
	CreatedAt time.Time
	ExpiresAt time.Time
}

func cleanEmail(s string) (string, error) {
	s = strings.ToLower(strings.TrimSpace(s))
	if a, err := mail.ParseAddress(s); err != nil || a.Address != s || len(s) > maxEmail {
		return "", kernel.Fail(kernel.Invalid, "enter a valid e-mail address")
	}
	return s, nil
}

func cleanName(s string) (string, error) {
	s = strings.TrimSpace(s)
	if n := utf8.RuneCountInString(s); n < 1 || n > maxName {
		return "", kernel.Fail(kernel.Invalid, "name must have 1 to %d characters", maxName)
	}
	return s, nil
}

func checkNewPassword(s string) error {
	if n := utf8.RuneCountInString(s); n < MinPassword || n > maxPassword {
		return kernel.Fail(kernel.Invalid, "password must have %d to %d characters", MinPassword, maxPassword)
	}
	return nil
}

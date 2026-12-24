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
	"unicode"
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
	ID    uuid.UUID
	Email string
	Name  string
	// PasswordHash is empty for who signs in with Google only.
	PasswordHash string
	// GoogleSub is Google's name for the person, empty if not connected.
	GoogleSub string
	// Idp is the person at the operator's identity provider, if connected.
	Idp       Subject
	Admin     bool
	CreatedAt time.Time
}

// Purpose of a link in a mail.
type Purpose string

// The purposes.
const (
	Registering Purpose = "register"
	NewPassword Purpose = "password"
	// ProvingGoogle is a code instead of a link: the address of a Google
	// account that Google does not speak for.
	ProvingGoogle Purpose = "google"
	UndoingGoogle Purpose = "google_undo"
	// ProvingIdp is a code too: it connects the account of this address with
	// one at the operator's identity provider.
	ProvingIdp Purpose = "idp"
)

// Link is what a link or a code in a mail stands for. It works once.
type Link struct {
	TokenHash []byte
	Purpose   Purpose
	Email     string
	// Name and PasswordHash are those of a registration, Name and GoogleSub
	// those of a sign-in with Google, Idp that of a connection.
	Name, PasswordHash, GoogleSub string
	Idp                           Subject
	ExpiresAt                     time.Time
}

// Identity is what Google says about a person.
type Identity struct {
	Sub, Email, Name string
	// Verified: Google has checked, at some time, that the address is theirs.
	Verified bool
	// HostedDomain is the domain of their Google Workspace, empty without one.
	HostedDomain string
}

// SpeaksForAddress reports whether Google knows who owns the address today.
// It does if it hosts the address. Any other address it has checked once, and
// the mailbox may belong to somebody else by now:
// https://developers.google.com/identity/gsi/web/guides/verify-google-id-token
func (i Identity) SpeaksForAddress() bool {
	return strings.HasSuffix(strings.ToLower(i.Email), "@gmail.com") || i.Verified && i.HostedDomain != ""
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

// cleanCode takes a code as people type it: with or without the dash, in
// small letters, with a space at the end.
func cleanCode(s string) string {
	return strings.Map(func(r rune) rune {
		if r == '-' || unicode.IsSpace(r) {
			return -1
		}
		return unicode.ToUpper(r)
	}, s)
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

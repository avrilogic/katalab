// Package kernel holds the few words every module shares: errors with a
// kind, the actor of a call, the clock and the source of ids. It knows the
// standard library only.
package kernel

import (
	"errors"
	"fmt"
	"time"
	"uuid"
)

// Kind says what went wrong in terms of the domain. The rpc edge turns it
// into a Connect code (platform/rpcx), nobody else does.
type Kind int

const (
	// Invalid: the input breaks a rule on its own.
	Invalid Kind = iota + 1
	// NotFound: there is no such thing, or it belongs to somebody else.
	NotFound
	// Unauthenticated: nobody is signed in.
	Unauthenticated
	// Forbidden: the actor may not do this.
	Forbidden
	// Exists: a name that must be unique is taken.
	Exists
	// Precondition: the state does not allow it.
	Precondition
	// Conflict: somebody changed it since the caller read it.
	Conflict
	// Exhausted: a limit is reached for now.
	Exhausted
	// Unavailable: something this needs does not work at the moment.
	Unavailable
)

// Error is a refusal with a text for the caller. Any other error is a fault:
// it is logged and the caller learns nothing about it.
type Error struct {
	Kind Kind
	Msg  string
}

func (e *Error) Error() string { return e.Msg }

// Fail builds a refusal. The text says what is wrong and what to do.
func Fail(kind Kind, format string, args ...any) error {
	return &Error{Kind: kind, Msg: fmt.Sprintf(format, args...)}
}

// Is reports whether err is a refusal of this kind.
func Is(err error, kind Kind) bool {
	var e *Error
	return errors.As(err, &e) && e.Kind == kind
}

// Actor is who makes the call. Every store method over owned data takes it.
type Actor struct {
	ID    uuid.UUID
	Admin bool
	// Guest is a browser without an account. Its ID is zero as long as it has
	// done nothing that has to be remembered.
	Guest bool
	// Silent is what idp is called if it keeps an eye on them and was not heard for
	// a quarter of an hour: then nobody knows whether they are still an admin.
	Silent string
}

// Manages refuses who may not look after this installation now.
func (a Actor) Manages() error {
	switch {
	case !a.Admin:
		return Fail(Forbidden, "only an admin can do this")
	case a.Silent != "":
		return Fail(Unavailable, "%s has not answered for a while, so nobody knows whether you are still an admin here; this goes on by itself once it is back", a.Silent)
	}
	return nil
}

// Clock returns the current time. The core never calls time.Now itself.
type Clock func() time.Time

// IDs returns a new id. The ids ascend with time (UUIDv7), so sorting by id
// sorts by creation.
type IDs func() uuid.UUID

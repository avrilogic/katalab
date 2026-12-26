package account

import (
	"context"

	"katalab/internal/kernel"
)

// The connection with idp that an admin makes with one line (docu/architecture.md,
// "Connected by one line").

// LineFrom says who says which idp it is.
type LineFrom string

const (
	// FromNowhere: nobody can, for KataLab has no address that idp could send people
	// back to, or no key to seal the connection with.
	FromNowhere LineFrom = "nowhere"
	// FromPage: an admin, on a page.
	FromPage LineFrom = "page"
	// FromEnvironment: the configuration, with a line.
	FromEnvironment LineFrom = "environment"
	// FromSettings: the configuration, with the settings of a client (spec 014).
	FromSettings LineFrom = "settings"
)

// ConnectionState is where the connection stands.
type ConnectionState string

const (
	// ConnectionOff: there is no line.
	ConnectionOff ConnectionState = "off"
	// ConnectionTrying: it is tried again and again. Reason says what hinders it,
	// and is empty while nothing is known.
	ConnectionTrying ConnectionState = "trying"
	// ConnectionMade: connected, as Name there.
	ConnectionMade ConnectionState = "connected"
	// ConnectionAsking: an administrator of idp has to say yes, who needs Code.
	ConnectionAsking ConnectionState = "asking"
	// ConnectionBroken: somebody has to do something: Trouble.
	ConnectionBroken ConnectionState = "broken"
)

// Connection is a state with what belongs to it.
type Connection struct {
	State ConnectionState
	// Name is what KataLab is called at idp.
	Name string
	// Code says at idp that it is this installation and no other, and Link is where.
	Code, Link string
	Trouble    Trouble
	// Reason is for admins: parts of it come from outside.
	Reason string
}

// Trouble is why there is no connection. The page has the words for it
// (webui/src/lib/account/connection.ts).
type Trouble string

const (
	// TroubleRefused: the line was used, is too old, or was withdrawn; or it has
	// no pairing key, and nobody may ask there.
	TroubleRefused Trouble = "refused"
	// TroubleDeclined: KataLab asked, and an administrator of idp said no.
	TroubleDeclined Trouble = "declined"
	// TroubleOtherHost: the line was made for another address.
	TroubleOtherHost Trouble = "other_host"
	// TroubleNotIdp: somebody else answers in place of idp.
	TroubleNotIdp Trouble = "not_idp"
	// TroubleNotTaken: idp does not take what KataLab says about itself.
	TroubleNotTaken Trouble = "not_taken"
	// TroubleElsewhere: idp knows KataLab at another address.
	TroubleElsewhere Trouble = "elsewhere"
	// TroubleUnknown: idp does not know KataLab any more.
	TroubleUnknown Trouble = "unknown"
)

// Connection says how KataLab is connected with idp.
func (s *Service) Connection(actor kernel.Actor) (LineFrom, Connection, error) {
	// Also while idp is silent: that is when somebody looks.
	actor.Silent = ""
	if err := actor.Manages(); err != nil {
		return "", Connection{}, err
	}
	if s.Line == nil {
		return s.LineFrom, Connection{State: ConnectionOff}, nil
	}
	return s.LineFrom, s.Line.State(), nil
}

// Connect connects by a line that somebody pasted, also anew. It asks for the
// password again: whoever names idp decides who people are here. It returns how
// the first try ended.
func (s *Service) Connect(ctx context.Context, c Caller, password, line, client string) (Connection, error) {
	if err := c.Actor().Manages(); err != nil {
		return Connection{}, err
	}
	switch {
	case s.LineFrom == FromEnvironment || s.LineFrom == FromSettings:
		return Connection{}, kernel.Fail(kernel.Precondition, "the configuration says which idp it is; change it there")
	case s.LineFrom != FromPage || s.Line == nil:
		return Connection{}, kernel.Fail(kernel.Precondition, "KataLab needs an https address and a secret key of its own first")
	}
	if err := s.confirm(c, password, client); err != nil {
		return Connection{}, err
	}
	return s.Line.Connect(ctx, line)
}

// TryLineAgain tries the line of the configuration once more. After a no KataLab
// does not ask by itself, and nobody can paste a line here. It needs no password:
// which idp it is stays as it was.
func (s *Service) TryLineAgain(ctx context.Context, actor kernel.Actor) (Connection, error) {
	if err := actor.Manages(); err != nil {
		return Connection{}, err
	}
	if s.LineFrom != FromEnvironment || s.Line == nil {
		return Connection{}, kernel.Fail(kernel.Precondition, "the configuration has no line")
	}
	return s.Line.TryAgain(ctx)
}

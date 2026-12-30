package notification

import (
	"maps"
	"slices"

	"katalab/internal/kernel"
)

// Kind is what news is about, by its name in the database.
type Kind string

const (
	// Account: it opens in another way from now on, or not any more.
	Account Kind = "account"
	// Answers: the operator wrote back to what somebody reported.
	Answers Kind = "answers"
	// Budget: that of the tutor goes to its end.
	Budget Kind = "budget"
	// People: somebody made an account.
	People Kind = "people"
	// Leaving: accounts wait to be deleted.
	Leaving Kind = "leaving"
)

// kinds are all that there is to tell. One more needs a line here, its words and whom it is
// for in the wiring, and an icon in the page (webui/src/lib/notifications/kinds.ts).
var kinds = []struct {
	Kind
	// mails is when its mail may come. Whoever got into an account would first
	// switch off what tells its owner, so what guards the account has no choice.
	mails []Mail
	// quiet is when it comes for whoever chose nothing.
	quiet Mail
}{
	{Kind: Account, mails: []Mail{AtOnce}, quiet: AtOnce},
	{Kind: Answers, mails: []Mail{AtOnce, Daily, Never}, quiet: AtOnce},
	// Somebody has to look after it, or the tutor stops for everybody.
	{Kind: Budget, mails: []Mail{AtOnce, Daily}, quiet: AtOnce},
	{Kind: People, mails: []Mail{AtOnce, Daily, Never}, quiet: Never},
	// Somebody has to say yes, or they stay for ever.
	{Kind: Leaving, mails: []Mail{AtOnce, Daily}, quiet: AtOnce},
}

// Mail is when a mail comes. Another way, e.g. to a phone, is a field of its own in
// Way.
type Mail string

const (
	AtOnce Mail = "at_once"
	// Daily is with everything else of the day.
	Daily Mail = "daily"
	Never Mail = "never"
)

// Way is how one kind reaches somebody.
type Way struct {
	// Listed: it is in the list in the app.
	Listed bool
	Mail   Mail
}

// Preset is a choice for all kinds at once.
type Preset string

const (
	// Quiet: by mail at once only what cannot wait.
	Quiet Preset = "quiet"
	// All: everything by mail, at once.
	All Preset = "all"
	// Own: what was chosen for each kind.
	Own Preset = "own"
)

// Free are the kinds that leave a choice.
func Free() []Kind {
	var free []Kind
	for _, k := range kinds {
		if len(k.mails) > 1 {
			free = append(free, k.Kind)
		}
	}
	return free
}

// Mails are when its mail may come. One that this version does not know has none.
func (k Kind) Mails() []Mail {
	for _, known := range kinds {
		if known.Kind == k {
			return known.mails
		}
	}
	return nil
}

func (k Kind) quiet() Mail {
	for _, known := range kinds {
		if known.Kind == k {
			return known.quiet
		}
	}
	return Never
}

// Ways are what one person chose; the zero value is for whoever chose nothing. They
// are a value: a change makes new ones.
type Ways struct {
	preset Preset
	// own counts with the preset Own.
	own map[Kind]Way
}

// RestoreWays is for stores. What a kind does not allow (any more) is left out, and
// so is what this version does not know.
func RestoreWays(p Preset, own map[Kind]Way) Ways {
	own = maps.Clone(own)
	maps.DeleteFunc(own, func(k Kind, w Way) bool { return !allows(k, w.Mail) })
	if p != All && p != Own {
		p = Quiet
	}
	return Ways{preset: p, own: own}
}

func allows(k Kind, m Mail) bool { return len(k.Mails()) > 1 && slices.Contains(k.Mails(), m) }

// Preset is what they chose for all.
func (w Ways) Preset() Preset {
	if w.preset == "" {
		return Quiet
	}
	return w.preset
}

// Own is what they chose for each kind, for stores.
func (w Ways) Own() map[Kind]Way { return maps.Clone(w.own) }

// Way is how a kind goes now.
func (w Ways) Way(k Kind) Way {
	switch w.Preset() {
	case All:
		return Way{Listed: true, Mail: AtOnce}
	case Own:
		if own, chosen := w.own[k]; chosen {
			return own
		}
	}
	return Way{Listed: true, Mail: k.quiet()}
}

// WithPreset are the ways with another preset. Own goes on from what is shown.
func (w Ways) WithPreset(p Preset) (Ways, error) {
	switch p {
	case Quiet, All:
		return Ways{preset: p, own: w.own}, nil
	case Own:
		return w.written(), nil
	}
	return Ways{}, kernel.Fail(kernel.Invalid, "there is no such preset")
}

// With are the ways with another one for this kind.
func (w Ways) With(k Kind, way Way) (Ways, error) {
	if !allows(k, way.Mail) {
		return Ways{}, kernel.Fail(kernel.Precondition, "this mail cannot be switched off: it guards the account")
	}
	next := w.written()
	next.own[k] = way
	return next, nil
}

// written are the same ways, with each kind written down.
func (w Ways) written() Ways {
	own := map[Kind]Way{}
	for _, k := range Free() {
		own[k] = w.Way(k)
	}
	return Ways{preset: Own, own: own}
}

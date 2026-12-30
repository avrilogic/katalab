package account

import (
	"context"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// Somebody has deleted their account at idp for good (docu/architecture.md, "Gone at
// idp"). Nothing brings it back, so nothing else than that leads here: Closed can change.

const (
	// GoneADay is how many accounts idp can let go within a day before an admin has to
	// say yes: a mistake there shall not empty KataLab.
	GoneADay = 5
	aDay     = 24 * time.Hour
)

// Departures are how many accounts idp has let go lately, and how many of them wait.
type Departures struct{ Gone, Held int }

// leaving is what becomes of an account whose owner is gone at idp.
type leaving int

const (
	// leavesIdp: the link goes, and the account keeps the way in that it has here.
	leavesIdp leaving = iota + 1
	// leavesKataLab: it is deleted.
	leavesKataLab
	// leavesLater: an admin has to say yes first.
	leavesLater
	// waits: the same, and it does already.
	waits
)

// hasOwnWay: it is kept here, and somebody gets in without idp. Google counts also while
// KataLab does not offer it: that can change.
func (a Account) hasOwnWay() bool { return a.KeptBy == "" && a.OpensWithoutIdp(true) }

func judgeLeaving(a Account, d Departures) leaving {
	switch {
	case a.hasOwnWay():
		return leavesIdp
	case !a.HeldAt.IsZero():
		return waits
	case d.Gone+d.Held >= GoneADay:
		return leavesLater
	}
	return leavesKataLab
}

// Gone takes in that idp has deleted who for good. After an error it is told again.
func (s *Service) Gone(ctx context.Context, who Subject) error {
	// They may have come back from there once and never opened an account.
	if err := s.Store.ForgetWaysOf(ctx, who); err != nil {
		return err
	}
	a, err := s.Store.ByIdp(ctx, who)
	if kernel.Is(err, kernel.NotFound) {
		return nil
	}
	if err != nil {
		return err
	}
	now := s.Now()
	d, err := s.Store.Departures(ctx, now.Add(-aDay))
	if err != nil {
		return err
	}
	switch judgeLeaving(a, d) {
	case leavesIdp:
		return s.separate(ctx, a)
	case leavesKataLab:
		return s.remove(ctx, a, now)
	case leavesLater:
		if err := s.Store.Hold(ctx, a.ID, now); err != nil {
			return err
		}
		if d.Held == 0 { // else they know
			s.tell(ctx, Happened{What: Held, Provider: s.LabelOf(who.Issuer)})
		}
	}
	return kernel.Fail(kernel.Precondition, "more than %d accounts went within a day; an admin has to say yes under Administration, Accounts", GoneADay)
}

// LetGo is that yes, for those whom somebody has seen: others may wait since.
func (s *Service) LetGo(ctx context.Context, actor kernel.Actor, ids []uuid.UUID) error {
	if err := actor.Manages(); err != nil {
		return err
	}
	for _, id := range ids {
		a, err := s.Store.ByID(ctx, id)
		if kernel.Is(err, kernel.NotFound) || err == nil && a.HeldAt.IsZero() {
			continue
		}
		if err != nil {
			return err
		}
		if a.hasOwnWay() { // they have chosen a password since it waits
			err = s.separate(ctx, a)
		} else {
			err = s.remove(ctx, a, time.Time{})
		}
		if err != nil {
			return err
		}
	}
	return nil
}

// separate takes idp away from an account, which stays with the way in that it has here.
func (s *Service) separate(ctx context.Context, a Account) error {
	err := s.Store.Separate(ctx, a.Idp)
	if kernel.Is(err, kernel.NotFound) {
		return nil
	}
	if err == nil {
		s.changed()
		s.tell(ctx, Happened{What: Disconnected, Account: a, Provider: s.LabelOf(a.Idp.Issuer)})
	}
	return err
}

// remove deletes an account with everything in it, unless nobody is left then who looks
// after KataLab. gone is when idp let it go, if that counts for GoneADay.
func (s *Service) remove(ctx context.Context, a Account, gone time.Time) error {
	if a.Admin && a.EndsAt.IsZero() {
		n, err := s.Store.OtherAdmins(ctx, a.ID)
		if err != nil {
			return err
		}
		if n == 0 {
			return kernel.Fail(kernel.Precondition, "this is the account of the last admin; make somebody else an admin first")
		}
	}
	ended, err := s.Store.Delete(ctx, a, gone)
	if err != nil {
		return err
	}
	s.forget(ctx, ended...)
	s.changed()
	return nil
}

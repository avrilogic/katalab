package idp

import (
	"context"
	"errors"
	"testing"
	"uuid"

	"code.jeanavril.com/jean/idp-kit/go/channel"

	"katalab/internal/kernel"
	"katalab/internal/notification"
)

// one keeps what one person chose.
type one struct {
	notification.Store
	ways   notification.Ways
	broken error
}

func (o *one) Ways(context.Context, uuid.UUID) (notification.Ways, error) { return o.ways, o.broken }

func (o *one) SaveWays(_ context.Context, _ kernel.Actor, w notification.Ways) error {
	o.ways = w
	return nil
}

func TestSettings(t *testing.T) {
	store := &one{}
	s := Settings{
		Service: &notification.Service{Store: store},
		Offer: notification.Offer{
			Kinds: map[notification.Kind]notification.Label{
				notification.Answers: {Name: "Answers"}, notification.Budget: {Name: "Budget", Admins: true}, notification.People: {Name: "People", Admins: true},
				notification.Leaving: {Name: "Leaving", Admins: true},
			},
			Always: []string{"Your password is changed"},
		},
		Who: func(_ context.Context, subject string) (kernel.Actor, error) {
			if subject != "ada" && subject != "admin" {
				return kernel.Actor{}, kernel.Fail(kernel.NotFound, "there is no such account")
			}
			return kernel.Actor{Admin: subject == "admin"}, nil
		},
		Page: "/account/notifications",
	}
	ada := channel.Person{Account: "ada"}

	// Only what she can hear of, and only what leaves a choice.
	ways, err := s.Ways(t.Context(), ada)
	if err != nil || ways.Preset != channel.Quiet || len(ways.Ways) != 1 || ways.Ways[0].Name != "Answers" || len(ways.Always) != 1 || ways.Page != s.Page {
		t.Errorf("%+v %v", ways, err)
	}
	if ways, err = s.Ways(t.Context(), channel.Person{Account: "admin"}); err != nil || len(ways.Ways) != 4 || ways.Ways[1].Kind != "budget" || len(ways.Ways[1].Mails) != 2 {
		t.Errorf("an admin: %+v %v", ways, err)
	}
	ways, err = s.Choose(t.Context(), ada, "answers", false, channel.Daily)
	if err != nil || ways.Preset != channel.Own || ways.Ways[0].Listed || ways.Ways[0].Mail != channel.Daily || store.ways.Preset() != notification.Own {
		t.Errorf("%+v %v", ways, err)
	}
	if ways, err = s.ChoosePreset(t.Context(), ada, channel.All); err != nil || ways.Preset != channel.All || ways.Ways[0].Mail != channel.AtOnce {
		t.Errorf("%+v %v", ways, err)
	}

	// The rules are the same as here.
	var no channel.NotAllowed
	if _, err := s.Choose(t.Context(), ada, "account", false, channel.Never); !errors.As(err, &no) || store.ways.Preset() != notification.All {
		t.Errorf("what guards the account: %v", err)
	}
	if _, err := s.Ways(t.Context(), channel.Person{Account: "eve"}); !errors.Is(err, channel.ErrNoAccount) {
		t.Errorf("a stranger: %v", err)
	}
	store.broken = errors.New("no database")
	if _, err := s.Ways(t.Context(), ada); !errors.Is(err, store.broken) || errors.As(err, &no) {
		t.Errorf("broken: %v", err)
	}
}

// Package idp lets people choose at idp what they are told, on one page for all their
// programs. It translates between idp-kit and the core and decides nothing.
package idp

import (
	"context"

	"code.jeanavril.com/jean/idp-kit/go/channel"

	"katalab/internal/kernel"
	"katalab/internal/notification"
)

// Settings implements channel.Notifications.
type Settings struct {
	Service *notification.Service
	Offer   notification.Offer
	// Who finds somebody by their id at idp; kernel.NotFound: they have no account here.
	Who func(ctx context.Context, subject string) (kernel.Actor, error)
	// Page is where they choose here, as a path.
	Page string
}

var _ channel.Notifications = Settings{}

// Ways implements channel.Notifications.
func (s Settings) Ways(ctx context.Context, who channel.Person) (channel.Ways, error) {
	return s.answer(ctx, who, s.Service.Ways)
}

// ChoosePreset implements channel.Notifications.
func (s Settings) ChoosePreset(ctx context.Context, who channel.Person, p channel.Preset) (channel.Ways, error) {
	return s.answer(ctx, who, func(ctx context.Context, a kernel.Actor) (notification.Ways, error) {
		return s.Service.ChoosePreset(ctx, a, notification.Preset(p))
	})
}

// Choose implements channel.Notifications.
func (s Settings) Choose(ctx context.Context, who channel.Person, kind string, listed bool, m channel.Mail) (channel.Ways, error) {
	return s.answer(ctx, who, func(ctx context.Context, a kernel.Actor) (notification.Ways, error) {
		return s.Service.Choose(ctx, a, notification.Kind(kind), notification.Way{Listed: listed, Mail: notification.Mail(m)})
	})
}

func (s Settings) answer(ctx context.Context, who channel.Person, do func(context.Context, kernel.Actor) (notification.Ways, error)) (channel.Ways, error) {
	actor, err := s.Who(ctx, who.Account)
	if kernel.Is(err, kernel.NotFound) {
		return channel.Ways{}, channel.ErrNoAccount
	}
	if err != nil {
		return channel.Ways{}, err
	}
	ways, err := do(ctx, actor)
	if kernel.Is(err, kernel.Precondition) || kernel.Is(err, kernel.Invalid) {
		return channel.Ways{}, channel.NotAllowed(err.Error())
	}
	if err != nil {
		return channel.Ways{}, err
	}
	return s.write(ways, actor.Admin), nil
}

// The words of the kit are those of the core.
func (s Settings) write(w notification.Ways, admin bool) channel.Ways {
	all := channel.Ways{Preset: channel.Preset(w.Preset()), Always: s.Offer.Always, WithoutMail: s.Offer.WithoutMail, Page: s.Page}
	for _, k := range notification.Free() {
		way, label := w.Way(k), s.Offer.Kinds[k]
		if label.Admins && !admin {
			continue
		}
		one := channel.Way{Kind: string(k), Name: label.Name, Text: label.Text, Listed: way.Listed, Mail: channel.Mail(way.Mail)}
		for _, m := range k.Mails() {
			one.Mails = append(one.Mails, channel.Mail(m))
		}
		all.Ways = append(all.Ways, one)
	}
	return all
}

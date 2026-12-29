// Package rpc serves NotificationService. It translates between protobuf and the
// core and decides nothing.
package rpc

import (
	"context"
	"uuid"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/kernel"
	"katalab/internal/notification"
	"katalab/internal/platform/rpcx"
)

// Handler implements katalabv1connect.NotificationServiceHandler.
type Handler struct {
	Service *notification.Service
	// ForAdmins are the kinds that only admins hear of.
	ForAdmins map[notification.Kind]bool
	// WithoutMail: no mail server is set, and people see it.
	WithoutMail bool
}

var mails = map[notification.Mail]pb.MailWay{
	notification.AtOnce: pb.MailWay_MAIL_WAY_AT_ONCE,
	notification.Daily:  pb.MailWay_MAIL_WAY_DAILY,
	notification.Never:  pb.MailWay_MAIL_WAY_NEVER,
}

var presets = map[notification.Preset]pb.WaysPreset{
	notification.Quiet: pb.WaysPreset_WAYS_PRESET_QUIET,
	notification.All:   pb.WaysPreset_WAYS_PRESET_ALL,
	notification.Own:   pb.WaysPreset_WAYS_PRESET_OWN,
}

// from finds the word for a number of the contract; the core refuses the empty one.
func from[K comparable, V comparable](all map[K]V, wanted V) (k K) {
	for k, v := range all {
		if v == wanted {
			return k
		}
	}
	return k
}

func (h Handler) write(w notification.Ways) (pb.WaysPreset, []*pb.Way) {
	var list []*pb.Way
	for _, k := range notification.Free() {
		way := w.Way(k)
		one := &pb.Way{Kind: string(k), Admins: h.ForAdmins[k], Listed: way.Listed, Mail: mails[way.Mail]}
		for _, m := range k.Mails() {
			one.Mails = append(one.Mails, mails[m])
		}
		list = append(list, one)
	}
	return presets[w.Preset()], list
}

func (h Handler) LookAtBell(ctx context.Context, _ *pb.LookAtBellRequest) (*pb.LookAtBellResponse, error) {
	count, err := h.Service.Count(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.LookAtBellResponse{Count: count}, nil
}

func (h Handler) ListNotifications(ctx context.Context, r *pb.ListNotificationsRequest) (*pb.ListNotificationsResponse, error) {
	f := notification.Filter{OnlyNew: r.OnlyNew}
	if r.Before != "" {
		before, err := rpcx.ID(r.Before)
		if err != nil {
			return nil, err
		}
		f.Before = before
	}
	entries, more, err := h.Service.Entries(ctx, rpcx.Actor(ctx), f)
	if err != nil {
		return nil, err
	}
	count, err := h.Service.Count(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	res := &pb.ListNotificationsResponse{More: more, Count: count}
	for _, e := range entries {
		res.Entries = append(res.Entries, &pb.Notification{
			Id: e.ID.String(), Kind: string(e.Kind), Title: e.Title, Text: e.Text, Target: e.Target, At: rpcx.Time(e.At), Read: e.Read,
		})
	}
	return res, nil
}

func (h Handler) MarkRead(ctx context.Context, r *pb.MarkReadRequest) (*pb.MarkReadResponse, error) {
	if len(r.Ids) > 1000 {
		return nil, kernel.Fail(kernel.Invalid, "these are too many at once")
	}
	ids := make([]uuid.UUID, len(r.Ids))
	for i, text := range r.Ids {
		id, err := rpcx.ID(text)
		if err != nil {
			return nil, err
		}
		ids[i] = id
	}
	until := uuid.Nil()
	if r.Until != "" {
		id, err := rpcx.ID(r.Until)
		if err != nil {
			return nil, err
		}
		until = id
	}
	if err := h.Service.MarkRead(ctx, rpcx.Actor(ctx), ids, until); err != nil {
		return nil, err
	}
	count, err := h.Service.Count(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.MarkReadResponse{Count: count}, nil
}

func (h Handler) GetWays(ctx context.Context, _ *pb.GetWaysRequest) (*pb.GetWaysResponse, error) {
	w, err := h.Service.Ways(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	preset, ways := h.write(w)
	return &pb.GetWaysResponse{Preset: preset, Ways: ways, WithoutMail: h.WithoutMail}, nil
}

func (h Handler) ChoosePreset(ctx context.Context, r *pb.ChoosePresetRequest) (*pb.ChoosePresetResponse, error) {
	w, err := h.Service.ChoosePreset(ctx, rpcx.Actor(ctx), from(presets, r.Preset))
	if err != nil {
		return nil, err
	}
	preset, ways := h.write(w)
	return &pb.ChoosePresetResponse{Preset: preset, Ways: ways}, nil
}

func (h Handler) ChooseWay(ctx context.Context, r *pb.ChooseWayRequest) (*pb.ChooseWayResponse, error) {
	way := notification.Way{Listed: r.Listed, Mail: from(mails, r.Mail)}
	w, err := h.Service.Choose(ctx, rpcx.Actor(ctx), notification.Kind(r.Kind), way)
	if err != nil {
		return nil, err
	}
	preset, ways := h.write(w)
	return &pb.ChooseWayResponse{Preset: preset, Ways: ways}, nil
}

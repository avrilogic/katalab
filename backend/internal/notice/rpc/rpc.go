// Package rpc serves NoticeService. It translates between protobuf and the
// core and decides nothing.
package rpc

import (
	"context"
	"uuid"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/kernel"
	"katalab/internal/notice"
	"katalab/internal/platform/rpcx"
)

// Handler implements katalabv1connect.NoticeServiceHandler.
type Handler struct{ Service *notice.Service }

var states = map[notice.State]pb.NoticeState{
	notice.Draft:     pb.NoticeState_NOTICE_STATE_DRAFT,
	notice.Approved:  pb.NoticeState_NOTICE_STATE_APPROVED,
	notice.Sending:   pb.NoticeState_NOTICE_STATE_SENDING,
	notice.Delivered: pb.NoticeState_NOTICE_STATE_DELIVERED,
	notice.Failed:    pb.NoticeState_NOTICE_STATE_FAILED,
}

func fromState(s pb.NoticeState) (notice.State, error) {
	if s == pb.NoticeState_NOTICE_STATE_UNSPECIFIED {
		return "", nil
	}
	for state, p := range states {
		if p == s {
			return state, nil
		}
	}
	return "", kernel.Fail(kernel.Invalid, "unknown state %d", s)
}

func (h Handler) toProto(n *notice.Notice) *pb.Notice {
	d := n.Data()
	return &pb.Notice{
		Id: d.ID.String(), Version: d.Version, State: states[d.State],
		Title: d.Title, Text: d.Text, WebhookUrl: d.WebhookURL,
		Attempts: int32(d.Attempts), LastError: d.LastError,
		CreatedAt: rpcx.Time(d.CreatedAt), UpdatedAt: rpcx.Time(d.UpdatedAt), DeliveredAt: rpcx.Time(d.DeliveredAt),
		Stalled: h.Service.Stalled(n),
	}
}

func (h Handler) CreateNotice(ctx context.Context, r *pb.CreateNoticeRequest) (*pb.CreateNoticeResponse, error) {
	n, err := h.Service.Create(ctx, rpcx.Actor(ctx), notice.Content{Title: r.Title, Text: r.Text, WebhookURL: r.WebhookUrl})
	if err != nil {
		return nil, err
	}
	return &pb.CreateNoticeResponse{Notice: h.toProto(n)}, nil
}

func (h Handler) GetNotice(ctx context.Context, r *pb.GetNoticeRequest) (*pb.GetNoticeResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	n, err := h.Service.Get(ctx, rpcx.Actor(ctx), id)
	if err != nil {
		return nil, err
	}
	return &pb.GetNoticeResponse{Notice: h.toProto(n)}, nil
}

func (h Handler) ListNotices(ctx context.Context, r *pb.ListNoticesRequest) (*pb.ListNoticesResponse, error) {
	state, err := fromState(r.State)
	if err != nil {
		return nil, err
	}
	f := notice.Filter{State: state, Limit: int(r.PageSize)}
	if r.PageToken != "" {
		if f.Before, err = uuid.Parse(r.PageToken); err != nil {
			return nil, kernel.Fail(kernel.Invalid, "the page token is not valid; start with the first page")
		}
	}
	rows, next, err := h.Service.List(ctx, rpcx.Actor(ctx), f)
	if err != nil {
		return nil, err
	}
	res := &pb.ListNoticesResponse{}
	if next != uuid.Nil() {
		res.NextPageToken = next.String()
	}
	for _, s := range rows {
		res.Notices = append(res.Notices, &pb.NoticeSummary{
			Id: s.ID.String(), State: states[s.State], Title: s.Title, UpdatedAt: rpcx.Time(s.UpdatedAt),
		})
	}
	return res, nil
}

func (h Handler) EditNotice(ctx context.Context, r *pb.EditNoticeRequest) (*pb.EditNoticeResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	n, err := h.Service.Edit(ctx, rpcx.Actor(ctx), id, r.Version, notice.Content{Title: r.Title, Text: r.Text, WebhookURL: r.WebhookUrl})
	if err != nil {
		return nil, err
	}
	return &pb.EditNoticeResponse{Notice: h.toProto(n)}, nil
}

func (h Handler) ApproveNotice(ctx context.Context, r *pb.ApproveNoticeRequest) (*pb.ApproveNoticeResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	n, err := h.Service.Approve(ctx, rpcx.Actor(ctx), id, r.Version)
	if err != nil {
		return nil, err
	}
	return &pb.ApproveNoticeResponse{Notice: h.toProto(n)}, nil
}

func (h Handler) SendNotice(ctx context.Context, r *pb.SendNoticeRequest) (*pb.SendNoticeResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	n, err := h.Service.Send(ctx, rpcx.Actor(ctx), id, r.Version)
	if err != nil {
		return nil, err
	}
	return &pb.SendNoticeResponse{Notice: h.toProto(n)}, nil
}

func (h Handler) DeleteNotice(ctx context.Context, r *pb.DeleteNoticeRequest) (*pb.DeleteNoticeResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	if err := h.Service.Delete(ctx, rpcx.Actor(ctx), id, r.Version); err != nil {
		return nil, err
	}
	return &pb.DeleteNoticeResponse{}, nil
}

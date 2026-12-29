// Package rpc serves MailService.
package rpc

import (
	"context"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/mail"
	"katalab/internal/platform/rpcx"
)

// Handler implements katalabv1connect.MailServiceHandler.
type Handler struct{ Service *mail.Service }

func (h Handler) GetMailSettings(ctx context.Context, _ *pb.GetMailSettingsRequest) (*pb.GetMailSettingsResponse, error) {
	s, err := h.Service.Show(rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.GetMailSettingsResponse{Configured: s.Configured, Host: s.Host, From: s.From}, nil
}

func (h Handler) SendTestMail(ctx context.Context, r *pb.SendTestMailRequest) (*pb.SendTestMailResponse, error) {
	to, err := h.Service.SendTest(ctx, rpcx.Actor(ctx), r.To)
	if err != nil {
		return nil, err
	}
	return &pb.SendTestMailResponse{To: to}, nil
}

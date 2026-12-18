// Package rpc serves ReportService.
package rpc

import (
	"context"
	"uuid"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/kernel"
	"katalab/internal/platform/rpcx"
	"katalab/internal/report"
)

// Handler implements katalabv1connect.ReportServiceHandler.
type Handler struct {
	Service *report.Service
	// TrustProxy takes the client's address from X-Forwarded-For; only
	// behind a proxy that sets it.
	TrustProxy bool
}

var kinds = map[pb.ReportKind]report.Kind{
	pb.ReportKind_REPORT_KIND_BUG:      report.Bug,
	pb.ReportKind_REPORT_KIND_IDEA:     report.Idea,
	pb.ReportKind_REPORT_KIND_QUESTION: report.Question,
}

// SubmitReport implements katalabv1connect.ReportServiceHandler.
func (h Handler) SubmitReport(ctx context.Context, r *pb.SubmitReportRequest) (*pb.SubmitReportResponse, error) {
	id, err := uuid.Parse(r.RequestId)
	if err != nil {
		return nil, kernel.Fail(kernel.Invalid, "the request id must be a UUID")
	}
	d := r.GetDetails()
	n, err := h.Service.Submit(ctx, rpcx.Actor(ctx), rpcx.Client(ctx, h.TrustProxy), report.Report{
		RequestID: id, Kind: kinds[r.Kind], Title: r.Title, Text: r.Text, Contact: r.Contact, Screenshot: r.Screenshot,
		Page: d.GetPage(), Exercise: d.GetExerciseId(), LastResult: d.GetLastResult(), Agent: d.GetBrowser(),
	})
	if err != nil {
		return nil, err
	}
	return &pb.SubmitReportResponse{Number: int32(n)}, nil
}

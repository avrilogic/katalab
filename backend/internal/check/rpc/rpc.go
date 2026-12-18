// Package rpc serves RunnerService. It translates between protobuf and the
// core, checks the token and refuses everything while the isolation is not
// proven.
package rpc

import (
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"log/slog"
	"sync/atomic"

	"connectrpc.com/connect/v2"
	"google.golang.org/protobuf/types/known/durationpb"

	pb "katalab/gen/katalab/runner/v1"
	"katalab/internal/check"
	"katalab/internal/kernel"
)

// Handler implements runnerv1connect.RunnerServiceHandler.
type Handler struct {
	Service *check.Service
	// problem is why no job may run; empty if the isolation is proven.
	problem atomic.Pointer[string]
}

// SetReady notes the outcome of a proof. Until the first one nothing runs.
func (h *Handler) SetReady(err error) {
	var p string
	if err != nil {
		p = err.Error()
	}
	h.problem.Store(&p)
}

// Ready returns why no job may run, or "".
func (h *Handler) Ready() string {
	if p := h.problem.Load(); p != nil {
		return *p
	}
	return "the isolation has not been checked yet"
}

// RequireToken lets only the backend in.
func RequireToken(token string) connect.ServerInterceptor {
	want := sha256.Sum256([]byte("Bearer " + token))
	return func(next connect.ServerFunc) connect.ServerFunc {
		return func(ctx context.Context, spec connect.Spec, stream connect.ServerStream) error {
			info, ok := connect.CallInfoForServerContext(ctx)
			if !ok {
				return kernel.Fail(kernel.Unauthenticated, "no token")
			}
			got := sha256.Sum256([]byte(info.RequestHeader().Get("Authorization")))
			if subtle.ConstantTimeCompare(got[:], want[:]) != 1 {
				return kernel.Fail(kernel.Unauthenticated, "the runner takes calls from the backend only")
			}
			return next(ctx, spec, stream)
		}
	}
}

// Check implements runnerv1connect.RunnerServiceHandler.
func (h *Handler) Check(ctx context.Context, r *pb.CheckRequest) (*pb.CheckResponse, error) {
	if p := h.Ready(); p != "" {
		return nil, kernel.Fail(kernel.Unavailable, "the runner is not ready: %s", p)
	}
	res, err := h.Service.Check(ctx, check.Job{
		Language: check.Language(r.Language), Source: r.Source, HasTests: r.HasTests, StrictLints: r.StrictLints,
		Files: r.Files, Relax: r.Relax, Assembly: r.Assembly,
	})
	if err != nil {
		return nil, err
	}
	out := &pb.CheckResponse{Verdict: string(res.Verdict), Limit: res.Limit, Assembly: res.Assembly, Cut: res.Cut, Trace: res.Trace}
	var took int64
	for _, s := range res.Steps {
		out.Steps = append(out.Steps, &pb.CheckStep{
			Kind: string(s.Kind), ExitCode: int32(s.ExitCode), Output: s.Output, Truncated: s.Truncated, Duration: durationpb.New(s.Duration),
		})
		took += s.Duration.Milliseconds()
	}
	// Never the source or the output.
	slog.Info("checked", "language", r.Language, "verdict", res.Verdict, "ms", took)
	return out, nil
}

// GetStatus implements runnerv1connect.RunnerServiceHandler.
func (h *Handler) GetStatus(ctx context.Context, _ *pb.GetStatusRequest) (*pb.GetStatusResponse, error) {
	p := h.Ready()
	res := &pb.GetStatusResponse{Ready: p == "", Reason: p, Capacity: int32(cap(h.Service.Places))}
	for _, l := range check.Languages {
		res.Languages = append(res.Languages, string(l))
	}
	n, err := h.Service.Sandboxes.Count(ctx)
	if err != nil && p == "" {
		res.Ready, res.Reason = false, "the sandbox host does not answer"
	}
	res.Sandboxes = int32(n)
	return res, nil
}

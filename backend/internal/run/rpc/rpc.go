// Package rpc is both edges of a run: RunService for the browser and the
// client for the runners. Protobuf ends here.
package rpc

import (
	"context"
	"log/slog"
	"maps"
	"slices"
	"time"

	"connectrpc.com/connect/v2"
	"google.golang.org/protobuf/types/known/durationpb"

	pb "katalab/gen/katalab/v1"
	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/platform/rpcx"
	"katalab/internal/run"
)

// Handler implements katalabv1connect.RunServiceHandler.
type Handler struct {
	Service *run.Service
	// TrustProxy: see rpcx.Client.
	TrustProxy bool
}

var verdicts = map[string]pb.RunVerdict{
	"solved":           pb.RunVerdict_RUN_VERDICT_SOLVED,
	"does_not_compile": pb.RunVerdict_RUN_VERDICT_DOES_NOT_COMPILE,
	"tests_failed":     pb.RunVerdict_RUN_VERDICT_TESTS_FAILED,
	"lint_failed":      pb.RunVerdict_RUN_VERDICT_LINT_FAILED,
	"program_failed":   pb.RunVerdict_RUN_VERDICT_PROGRAM_FAILED,
	"time_limit":       pb.RunVerdict_RUN_VERDICT_TIME_LIMIT,
	"memory_limit":     pb.RunVerdict_RUN_VERDICT_MEMORY_LIMIT,
	"output_limit":     pb.RunVerdict_RUN_VERDICT_OUTPUT_LIMIT,
	run.WrongAnswer:    pb.RunVerdict_RUN_VERDICT_WRONG_ANSWER,
	run.TooSlow:        pb.RunVerdict_RUN_VERDICT_TOO_SLOW,
}

var kinds = map[string]pb.RunStepKind{
	"build": pb.RunStepKind_RUN_STEP_KIND_BUILD,
	"test":  pb.RunStepKind_RUN_STEP_KIND_TEST,
	"lint":  pb.RunStepKind_RUN_STEP_KIND_LINT,
	"run":   pb.RunStepKind_RUN_STEP_KIND_RUN,
}

// CheckSolution implements katalabv1connect.RunServiceHandler.
func (h Handler) CheckSolution(ctx context.Context, r *pb.CheckSolutionRequest, stream katalabv1connect.RunServiceCheckSolutionServerStream) error {
	if info, ok := connect.CallInfoForServerContext(ctx); ok {
		// nginx (edgegate) would hold the progress back.
		info.ResponseHeader().Set("X-Accel-Buffering", "no")
	}
	arrived, started := time.Now(), time.Time{}
	res, err := h.Service.Check(ctx, rpcx.Actor(ctx), rpcx.Client(ctx, h.TrustProxy), r.ExerciseId, r.Source, r.ReviewFor, r.Submit, func(o run.Outlook) error {
		if o.Position == 0 {
			started = time.Now()
			return stream.Send(&pb.CheckSolutionResponse{Event: &pb.CheckSolutionResponse_Started{Started: &pb.RunStarted{}}})
		}
		return stream.Send(&pb.CheckSolutionResponse{Event: &pb.CheckSolutionResponse_Waiting{Waiting: &pb.RunWaiting{
			Position: int32(o.Position), Estimate: durationpb.New(o.In),
		}}})
	})
	// Never the source or the output.
	log := slog.With("exercise", r.ExerciseId, "guest", rpcx.Actor(ctx).Guest, "waiting", h.Service.Waiting(), "ms", time.Since(arrived).Milliseconds())
	if err != nil {
		log.Info("run without verdict", "reason", err)
		return err
	}
	log.Info("run", "verdict", res.Verdict, "waited_ms", started.Sub(arrived).Milliseconds())
	return stream.Send(&pb.CheckSolutionResponse{Event: &pb.CheckSolutionResponse_Result{Result: result(res)}})
}

// ShowAssembly implements katalabv1connect.RunServiceHandler.
func (h Handler) ShowAssembly(ctx context.Context, r *pb.ShowAssemblyRequest) (*pb.ShowAssemblyResponse, error) {
	arrived := time.Now()
	res, err := h.Service.ShowAssembly(ctx, rpcx.Actor(ctx), rpcx.Client(ctx, h.TrustProxy), r.ExerciseId, r.Source, r.Level)
	log := slog.With("exercise", r.ExerciseId, "level", r.Level, "ms", time.Since(arrived).Milliseconds())
	if err != nil {
		log.Info("assembly without verdict", "reason", err)
		return nil, err
	}
	log.Info("assembly", "verdict", res.Verdict, "bytes", len(res.Assembly))
	return &pb.ShowAssemblyResponse{Result: result(res), Listing: res.Assembly, Cut: res.Cut}, nil
}

// result turns what the runner answered into the contract.
func result(res run.Result) *pb.RunResult {
	out := &pb.RunResult{Verdict: verdicts[res.Verdict], Limit: res.Limit, Passed: int32(res.Passed), Total: int32(res.Total), Failed: int32(res.Failed), Complexity: res.Complexity}
	for _, c := range res.Cases {
		out.Cases = append(out.Cases, &pb.RunCase{
			Index: int32(c.Index), Example: c.Example, Passed: c.Passed, Shown: c.Shown, Input: c.Input, Expected: c.Expected, Actual: c.Actual,
			Size: c.Size, Ms: int32(c.Ms), Slow: c.Slow, Correct: c.Correct,
		})
	}
	for _, s := range res.Steps {
		out.Steps = append(out.Steps, &pb.RunStep{
			Kind: kinds[s.Kind], Output: s.Output, Truncated: s.Truncated, Duration: durationpb.New(s.Duration),
		})
	}
	if t := res.Trace; t != nil {
		out.Trace = &pb.RunTrace{End: t.End}
		for _, st := range t.Steps {
			step := &pb.TraceStep{Line: int32(st.Line), Flags: st.Flags}
			for _, name := range run.Registers {
				if v, ok := st.Registers[name]; ok {
					step.Registers = append(step.Registers, &pb.TraceRegister{Name: name, Value: v})
				}
			}
			for _, a := range slices.Sorted(maps.Keys(st.Stack)) {
				step.Stack = append(step.Stack, &pb.TraceWord{Address: a, Value: st.Stack[a]})
			}
			out.Trace.Steps = append(out.Trace.Steps, step)
		}
	}
	return out
}

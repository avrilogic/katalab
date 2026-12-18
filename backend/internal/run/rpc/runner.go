package rpc

import (
	"context"
	"net/http"
	"time"

	"connectrpc.com/connect/v2"
	"connectrpc.com/connect/v2/connecthttp"

	runnerpb "katalab/gen/katalab/runner/v1"
	"katalab/gen/katalab/runner/v1/runnerv1connect"
	"katalab/internal/kernel"
	"katalab/internal/run"
)

// Runner calls a katalab-runner.
type Runner struct {
	client runnerv1connect.RunnerServiceClient
}

var _ run.Runner = Runner{}

type withToken struct {
	token string
	next  http.RoundTripper
}

func (w withToken) RoundTrip(r *http.Request) (*http.Response, error) {
	r = r.Clone(r.Context())
	r.Header.Set("Authorization", "Bearer "+w.token)
	return w.next.RoundTrip(r)
}

// NewRunner returns the runner at url.
func NewRunner(url, token string) Runner {
	// A transport of its own: the default one would use a proxy from the
	// environment and hand it the token.
	client := &http.Client{
		Transport:     withToken{token, &http.Transport{MaxIdleConnsPerHost: 16, IdleConnTimeout: time.Minute}},
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}
	return Runner{runnerv1connect.NewRunnerServiceClient(connect.NewClient(connecthttp.NewTransport(client, url)))}
}

// Status implements run.Runner.
func (r Runner) Status(ctx context.Context) (run.Status, error) {
	ctx, cancel := context.WithTimeout(ctx, time.Second)
	defer cancel()
	s, err := r.client.GetStatus(ctx, &runnerpb.GetStatusRequest{})
	if err != nil {
		return run.Status{}, err
	}
	return run.Status{Ready: s.Ready, Capacity: int(s.Capacity), Languages: s.Languages}, nil
}

// Check implements run.Runner. The limits of a job are the runner's; two
// minutes only bound a runner that has gone silent.
func (r Runner) Check(ctx context.Context, j run.Job) (run.Result, error) {
	ctx, cancel := context.WithTimeout(ctx, 2*time.Minute)
	defer cancel()
	res, err := r.client.Check(ctx, &runnerpb.CheckRequest{
		Language: j.Exercise.Language, Source: j.Source, HasTests: j.Exercise.HasTests, StrictLints: j.Exercise.StrictLints,
		Files: j.Exercise.Files, Relax: j.Exercise.Relax, Assembly: j.Assembly,
	})
	if connect.CodeOf(err) == connect.CodeInvalidArgument {
		return run.Result{}, kernel.Fail(kernel.Invalid, "the runner refused the source text")
	}
	if err != nil {
		return run.Result{}, err
	}
	out := run.Result{Verdict: res.Verdict, Limit: res.Limit, Assembly: res.Assembly, Cut: res.Cut, TraceText: res.Trace}
	for _, s := range res.Steps {
		out.Steps = append(out.Steps, run.Step{Kind: s.Kind, Output: s.Output, Truncated: s.Truncated, Duration: s.Duration.AsDuration()})
	}
	return out, nil
}

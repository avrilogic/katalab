package rpc_test

import (
	"context"
	"encoding/json"
	"net/http"
	"os"
	"path"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"connectrpc.com/connect/v2"
	"connectrpc.com/connect/v2/connecthttp"

	"katalab/exercises"
	pb "katalab/gen/katalab/runner/v1"
	"katalab/gen/katalab/runner/v1/runnerv1connect"
)

// These tests ask a running runner (docker compose up -d runner), as the
// backend does. So they check the same thing on a PC and on the real machine.

func env(name, def string) string {
	if v := os.Getenv(name); v != "" {
		return v
	}
	return def
}

type withToken struct{ token string }

func (w withToken) RoundTrip(r *http.Request) (*http.Response, error) {
	r = r.Clone(r.Context())
	r.Header.Set("Authorization", "Bearer "+w.token)
	return http.DefaultTransport.RoundTrip(r)
}

func client(token string) runnerv1connect.RunnerServiceClient {
	url := env("KATALAB_TEST_RUNNER_URL", "http://localhost:8821")
	return runnerv1connect.NewRunnerServiceClient(connect.NewClient(
		connecthttp.NewTransport(&http.Client{Transport: withToken{token}}, url)))
}

// runner returns a client for the runner. Without one the test is skipped,
// with KATALAB_TEST_REQUIRE_RUNNER=1 it fails.
func runner(t *testing.T) runnerv1connect.RunnerServiceClient {
	t.Helper()
	c := client(env("KATALAB_TEST_RUNNER_TOKEN", "development-only-runner-token-0000"))
	ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
	defer cancel()
	s, err := c.GetStatus(ctx, &pb.GetStatusRequest{})
	if err == nil && s.Ready {
		return c
	}
	if os.Getenv("KATALAB_TEST_REQUIRE_RUNNER") == "1" {
		t.Fatalf("no runner: %v %v", err, s)
	}
	t.Skipf("no runner: %v %v", err, s)
	return nil
}

// run returns the answer and the output of the last step.
func run(t *testing.T, c runnerv1connect.RunnerServiceClient, r *pb.CheckRequest) (*pb.CheckResponse, string) {
	t.Helper()
	res, err := c.Check(t.Context(), r)
	if err != nil {
		t.Fatal(err)
	}
	return res, res.Steps[len(res.Steps)-1].Output
}

// empty waits until no sandbox is left. Usually that is at once; after a
// fork bomb under load Docker can need ten seconds to end one.
func empty(t *testing.T, c runnerv1connect.RunnerServiceClient) {
	t.Helper()
	var left int32
	for range 200 {
		s, err := c.GetStatus(t.Context(), &pb.GetStatusRequest{})
		if err != nil {
			t.Fatal(err)
		}
		if left = s.Sandboxes; left == 0 {
			return
		}
		time.Sleep(100 * time.Millisecond)
	}
	t.Errorf("%d sandboxes are left", left)
}

// Every solution is solved, every original is not (SC-004).
func TestExercises(t *testing.T) {
	c := runner(t)
	raw, err := exercises.Files.ReadFile("index.json")
	if err != nil {
		t.Fatal(err)
	}
	var index []struct {
		ID, Language, File string
		HasTests           bool `json:"has_tests"`
		StrictLints        bool `json:"strict_lints"`
	}
	if err := json.Unmarshal(raw, &index); err != nil {
		t.Fatal(err)
	}
	for _, e := range index {
		for _, solved := range []bool{false, true} {
			file := e.File
			if solved {
				file = path.Join(path.Dir(file), "solutions", path.Base(file))
			}
			src, err := exercises.Files.ReadFile(file)
			if err != nil {
				t.Fatal(err)
			}
			res, out := run(t, c, &pb.CheckRequest{Language: e.Language, Source: string(src), HasTests: e.HasTests, StrictLints: e.StrictLints})
			if (res.Verdict == "solved") != solved {
				t.Errorf("%s: %s\n%s", file, res.Verdict, out)
			}
			t.Logf("%-45s %s", file, res.Verdict)
		}
	}
	empty(t, c)
}

func TestNotTheBackend(t *testing.T) {
	runner(t)
	for _, token := range []string{"", "wrong"} {
		_, err := client(token).Check(t.Context(), &pb.CheckRequest{Language: "c", Source: "int main(void){return 0;}"})
		if connect.CodeOf(err) != connect.CodeUnauthenticated {
			t.Errorf("token %q: %v", token, err)
		}
	}
}

func TestMessagesNameTheLine(t *testing.T) {
	c := runner(t)
	for _, r := range []*pb.CheckRequest{
		{Language: "rust", Source: "fn main() {\n    let x: i32 = \"a\";\n}\n"},
		{Language: "c", Source: "int main(void) {\n    return a;\n}\n"},
	} {
		res, out := run(t, c, r)
		if res.Verdict != "does_not_compile" || !strings.Contains(out, "exercise."+map[string]string{"rust": "rs", "c": "c"}[r.Language]+":2:") {
			t.Errorf("%s\n%s", res.Verdict, out)
		}
	}
}

// How long an exercise takes, alone and with every place taken. Only
// measured: go test -run Speed -v (docu/runner.md).
func TestSpeed(t *testing.T) {
	if !testing.Verbose() {
		t.Skip("only with -v")
	}
	c := runner(t)
	s, err := c.GetStatus(t.Context(), &pb.GetStatusRequest{})
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range []struct {
		name, file, language string
		tests                bool
	}{
		{"Rust with tests", "rustlings/solutions/if1.rs", "rust", true},
		{"Rust without tests", "rustlings/solutions/variables1.rs", "rust", false},
		{"C", "clings/solutions/deref.c", "c", false},
	} {
		src, err := exercises.Files.ReadFile(e.file)
		if err != nil {
			t.Fatal(err)
		}
		for _, at := range []int{1, int(s.Capacity)} {
			var wg sync.WaitGroup
			var mu sync.Mutex
			var times []time.Duration
			for range at {
				wg.Go(func() {
					for range 10 {
						start := time.Now()
						_, err := c.Check(t.Context(), &pb.CheckRequest{Language: e.language, Source: string(src), HasTests: e.tests})
						if err != nil {
							t.Error(err)
							return
						}
						mu.Lock()
						times = append(times, time.Since(start).Round(time.Millisecond))
						mu.Unlock()
					}
				})
			}
			wg.Wait()
			slices.Sort(times)
			if len(times) > 0 {
				t.Logf("%-20s %d at once: median %s, 95 %% within %s", e.name, at, times[len(times)/2], times[len(times)*95/100])
			}
		}
	}
}

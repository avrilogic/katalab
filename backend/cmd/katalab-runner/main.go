// Command katalab-runner checks source texts in sandboxes. The backend calls
// it; docu/runner.md describes it.
//
//	katalab-runner serve
//	katalab-runner healthcheck      for the container, which has no curl
package main

import (
	"context"
	"errors"
	"fmt"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"

	"connectrpc.com/connect/v2"
	"connectrpc.com/connect/v2/connecthttp"

	"katalab/gen/katalab/runner/v1/runnerv1connect"
	"katalab/internal/check"
	"katalab/internal/check/docker"
	"katalab/internal/check/rpc"
	"katalab/internal/platform/config"
	"katalab/internal/platform/rpcx"
)

// version is the image tag; the Dockerfile sets it.
var version = "dev"

func main() {
	slog.SetDefault(slog.New(slog.NewTextHandler(os.Stderr, nil)))
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	err := errors.New("usage: katalab-runner serve | healthcheck\n\nSettings come from KATALAB_RUNNER_* environment variables (docu/configuration.md).")
	if len(os.Args) == 2 {
		switch os.Args[1] {
		case "serve":
			err = serve(ctx)
		case "healthcheck":
			err = healthcheck(ctx)
		}
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "katalab-runner:", err)
		os.Exit(1)
	}
}

func serve(ctx context.Context) error {
	cfg, err := config.RunnerFromEnv()
	if err != nil {
		return err
	}
	boxes, err := docker.New(cfg.DockerHost, cfg.Name, docker.Limits{
		Memory: int64(cfg.MemoryMB) << 20, Disk: int64(cfg.DiskMB) << 20, CPUs: cfg.CPUs, Processes: int64(cfg.Processes),
	})
	if err != nil {
		return err
	}
	handler := &rpc.Handler{Service: &check.Service{
		Sandboxes: boxes, Places: make(chan struct{}, cfg.Capacity),
		Limits: check.Limits{
			BuildTime: cfg.BuildTime, RunTime: cfg.RunTime, Output: cfg.OutputKB << 10, Memory: int64(cfg.MemoryMB) << 20,
		},
	}}
	go watch(ctx, boxes, handler, cfg.BuildTime+cfg.RunTime+time.Minute)

	calls := connect.NewServer(rpcx.MapErrors, rpc.RequireToken(cfg.Token))
	runnerv1connect.RegisterRunnerServiceHandler(calls, handler)
	mux := http.NewServeMux()
	connecthttp.Mount(mux, calls, connecthttp.WithReadMaxBytes(256<<10))
	mux.HandleFunc("GET /readyz", func(w http.ResponseWriter, _ *http.Request) {
		if p := handler.Ready(); p != "" {
			http.Error(w, "not ready", http.StatusServiceUnavailable)
			return
		}
		_, _ = w.Write([]byte("ok"))
	})
	srv := &http.Server{Addr: cfg.Addr, Handler: mux, ReadHeaderTimeout: 10 * time.Second, IdleTimeout: 2 * time.Minute}
	failed := make(chan error, 1)
	go func() { failed <- srv.ListenAndServe() }()
	slog.Info("katalab-runner is listening", "addr", cfg.Addr, "capacity", cfg.Capacity, "version", version)
	select {
	case err := <-failed:
		return err
	case <-ctx.Done():
	}
	// Jobs under way may finish.
	ctx, cancel := context.WithTimeout(context.Background(), 25*time.Second)
	defer cancel()
	return srv.Shutdown(ctx)
}

// watch proves once a minute that sandboxes run under gVisor, every two
// seconds while they do not. It also removes sandboxes that should be gone.
func watch(ctx context.Context, boxes *docker.Sandboxes, h *rpc.Handler, oldest time.Duration) {
	age, last := time.Duration(0), "?" // at the start every sandbox is a leftover
	for ctx.Err() == nil {
		err := func() error {
			ctx, cancel := context.WithTimeout(ctx, 20*time.Second)
			defer cancel()
			if err := boxes.Clean(ctx, age); err != nil {
				return err
			}
			age = oldest
			_, err := boxes.Prove(ctx)
			return err
		}()
		h.SetReady(err)
		pause := time.Minute
		if err != nil {
			pause = 2 * time.Second
		}
		if now := h.Ready(); now != last {
			slog.Info("isolation", "ready", err == nil, "problem", now)
			last = now
		}
		select {
		case <-ctx.Done():
		case <-time.After(pause):
		}
	}
}

// healthcheck asks the local service's /readyz.
func healthcheck(ctx context.Context) error {
	addr := os.Getenv("KATALAB_RUNNER_ADDR")
	if addr == "" {
		addr = ":8821"
	}
	if strings.HasPrefix(addr, ":") {
		addr = "127.0.0.1" + addr
	}
	ctx, cancel := context.WithTimeout(ctx, 4*time.Second)
	defer cancel()
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, "http://"+addr+"/readyz", nil)
	if err != nil {
		return err
	}
	res, err := http.DefaultClient.Do(req)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return fmt.Errorf("readyz answered %d", res.StatusCode)
	}
	return nil
}

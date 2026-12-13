// Package server puts the pieces together. It is the only package that knows
// every module and its adapters.
package server

import (
	"context"
	"io/fs"
	"net/http"
	"time"
	"uuid"

	"connectrpc.com/connect/v2"
	"connectrpc.com/connect/v2/connecthttp"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/account"
	accountpg "katalab/internal/account/pg"
	accountrpc "katalab/internal/account/rpc"
	"katalab/internal/notice"
	noticepg "katalab/internal/notice/pg"
	noticerpc "katalab/internal/notice/rpc"
	"katalab/internal/notice/webhook"
	"katalab/internal/platform/config"
	"katalab/internal/platform/password"
	"katalab/internal/platform/rpcx"
	"katalab/internal/platform/webui"
	"katalab/internal/run"
	"katalab/internal/run/catalogue"
	runrpc "katalab/internal/run/rpc"
)

// now cuts to microseconds, the precision PostgreSQL stores.
func now() time.Time { return time.Now().UTC().Truncate(time.Microsecond) }

// Accounts wires the account module; the command line uses it alone.
func Accounts(db *pgxpool.Pool) *account.Service {
	return account.New(accountpg.NewStore(db), password.New(), now, uuid.NewV7)
}

// Handler serves the API, the probes and the web app. app may be nil.
func Handler(cfg config.Config, db *pgxpool.Pool, app fs.FS) http.Handler {
	accounts := accountrpc.Handler{Service: Accounts(db), CookieSecure: cfg.CookieSecure, TrustProxy: cfg.TrustProxy}
	notices := noticerpc.Handler{Service: &notice.Service{
		Store: noticepg.NewStore(db), Sender: webhook.New(), Hosts: cfg.WebhookHosts, Now: now, NewID: uuid.NewV7,
	}}

	var runners []run.Runner
	for _, url := range cfg.Runners {
		runners = append(runners, runrpc.NewRunner(url, cfg.RunnerToken))
	}
	runs := runrpc.Handler{Service: run.New(catalogue.Embedded(), runners, now)}

	rpc := connect.NewServer(rpcx.MapErrors, accounts.RequireSession)
	katalabv1connect.RegisterAccountServiceHandler(rpc, accounts)
	katalabv1connect.RegisterNoticeServiceHandler(rpc, notices)
	katalabv1connect.RegisterRunServiceHandler(rpc, runs)

	mux := http.NewServeMux()
	connecthttp.Mount(mux, rpc, connecthttp.WithReadMaxBytes(1<<20))
	mux.HandleFunc("GET /healthz", func(w http.ResponseWriter, _ *http.Request) { _, _ = w.Write([]byte("ok")) })
	mux.HandleFunc("GET /readyz", func(w http.ResponseWriter, r *http.Request) {
		ctx, cancel := context.WithTimeout(r.Context(), time.Second)
		defer cancel()
		if err := db.Ping(ctx); err != nil {
			http.Error(w, "database unavailable", http.StatusServiceUnavailable)
			return
		}
		_, _ = w.Write([]byte("ok"))
	})
	if app != nil {
		mux.Handle("/", webui.Handler(app))
	}
	// A page of another site cannot use the session cookie.
	return headers(http.NewCrossOriginProtection().Handler(mux))
}

// headers every answer carries.
func headers(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		h := w.Header()
		h.Set("X-Content-Type-Options", "nosniff")
		h.Set("X-Frame-Options", "DENY")
		h.Set("Referrer-Policy", "same-origin")
		next.ServeHTTP(w, r)
	})
}

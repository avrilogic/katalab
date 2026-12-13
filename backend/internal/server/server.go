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

	pb "katalab/gen/katalab/v1"
	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/account"
	"katalab/internal/account/google"
	"katalab/internal/account/mail"
	accountpg "katalab/internal/account/pg"
	accountrpc "katalab/internal/account/rpc"
	"katalab/internal/course"
	coursecatalogue "katalab/internal/course/catalogue"
	coursepg "katalab/internal/course/pg"
	courserpc "katalab/internal/course/rpc"
	"katalab/internal/platform/config"
	"katalab/internal/platform/password"
	"katalab/internal/platform/rpcx"
	"katalab/internal/platform/site"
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
func Handler(cfg config.Config, db *pgxpool.Pool, app fs.FS) (http.Handler, error) {
	people := Accounts(db)
	people.Options = account.Options{Registration: cfg.Registration, Guests: cfg.Guests, URL: cfg.PublicURL}
	if cfg.SMTPHost != "" {
		sender, err := mail.New(mail.Settings{
			Host: cfg.SMTPHost, User: cfg.SMTPUser, Password: cfg.SMTPPassword, From: cfg.MailFrom, Plain: cfg.SMTPPlain,
		})
		if err != nil {
			return nil, err
		}
		people.Mailer = sender
	}
	if cfg.GoogleID != "" {
		issuer := cfg.GoogleIssuer
		if issuer == "" {
			issuer = google.Issuer
		}
		people.Google = google.New(issuer, cfg.GoogleID, cfg.GoogleSecret, cfg.PublicURL+"/auth/google/callback")
	}
	imprint, privacy, err := site.Legal(cfg.LegalDir)
	if err != nil {
		return nil, err
	}
	about := site.Handler{Site: &pb.GetSiteResponse{
		Guests: cfg.Guests, Registration: cfg.Registration, Google: people.Google != nil, Mail: people.Mailer != nil,
		Imprint: imprint, Privacy: privacy,
	}}
	accounts := accountrpc.Handler{Service: people, CookieSecure: cfg.CookieSecure, TrustProxy: cfg.TrustProxy}
	courses := &course.Service{Store: coursepg.NewStore(db), Catalogue: coursecatalogue.Embedded(), Now: now}
	var runners []run.Runner
	for _, url := range cfg.Runners {
		runners = append(runners, runrpc.NewRunner(url, cfg.RunnerToken))
	}
	runs := runrpc.Handler{TrustProxy: cfg.TrustProxy, Service: run.New(catalogue.Embedded(), courses, runners, now)}

	rpc := connect.NewServer(rpcx.MapErrors, accounts.Authorize)
	katalabv1connect.RegisterSiteServiceHandler(rpc, about)
	katalabv1connect.RegisterAccountServiceHandler(rpc, accounts)
	katalabv1connect.RegisterCourseServiceHandler(rpc, courserpc.Handler{Service: courses})
	katalabv1connect.RegisterRunServiceHandler(rpc, runs)

	mux := http.NewServeMux()
	connecthttp.Mount(mux, rpc, connecthttp.WithReadMaxBytes(1<<20))
	accounts.GoogleRoutes(mux)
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
	return headers(http.NewCrossOriginProtection().Handler(mux)), nil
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

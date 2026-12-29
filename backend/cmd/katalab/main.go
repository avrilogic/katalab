// Command katalab runs the service.
//
//	katalab serve                                migrate the database and serve
//	katalab migrate                              only migrate
//	katalab create-admin --email E --name N      print the first password
//	                     [--for 24h]             and let the account end by itself
//	katalab take-accounts-back                   keep all accounts here again
//	katalab healthcheck                          for the container, which has no curl
package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/platform/config"
	"katalab/internal/platform/db"
	"katalab/internal/platform/webui"
	"katalab/internal/server"
)

const usage = `usage:
  katalab serve
  katalab migrate
  katalab create-admin --email <e-mail> --name <name> [--for <24h>]
  katalab take-accounts-back
  katalab healthcheck

Settings come from KATALAB_* environment variables (docu/configuration.md).`

// version is the image tag; the Dockerfile sets it.
var version = "dev"

func main() {
	slog.SetDefault(slog.New(slog.NewTextHandler(os.Stderr, nil)))
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer stop()
	if err := run(ctx, os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, "katalab:", err)
		os.Exit(1)
	}
}

func run(ctx context.Context, args []string) error {
	var command string
	if len(args) > 0 {
		command = args[0]
	}
	switch command {
	case "serve":
		return serve(ctx)
	case "migrate":
		_, pool, err := open(ctx)
		if err == nil {
			pool.Close()
			fmt.Println("the database is up to date")
		}
		return err
	case "create-admin":
		return createAdmin(ctx, args[1:])
	case "take-accounts-back":
		return takeAccountsBack(ctx)
	case "healthcheck":
		return healthcheck(ctx)
	}
	return errors.New(usage)
}

// open reads the settings, connects and migrates.
func open(ctx context.Context) (config.Config, *pgxpool.Pool, error) {
	cfg, err := config.FromEnv()
	if err != nil {
		return cfg, nil, err
	}
	pc, err := pgxpool.ParseConfig(cfg.DatabaseURL)
	if err != nil {
		return cfg, nil, errors.New("KATALAB_DATABASE_URL is not a PostgreSQL address")
	}
	pool, err := db.Open(ctx, pc)
	if err != nil {
		return cfg, nil, err
	}
	if err := db.Migrate(ctx, pool); err != nil {
		pool.Close()
		return cfg, nil, err
	}
	return cfg, pool, nil
}

func createAdmin(ctx context.Context, args []string) error {
	fl := flag.NewFlagSet("create-admin", flag.ContinueOnError)
	email := fl.String("email", "", "e-mail address to sign in with")
	name := fl.String("name", "", "display name")
	lasts := fl.String("for", "", "how long the account is for, e.g. 24h; empty: for good")
	if err := fl.Parse(args); err != nil {
		return err
	}
	_, pool, err := open(ctx)
	if err != nil {
		return err
	}
	defer pool.Close()
	a, password, err := server.Accounts(pool).Create(ctx, *email, *name, true, *lasts)
	if err != nil {
		return err
	}
	fmt.Printf("admin %s created; password (shown once): %s\n", a.Email, password)
	if !a.EndsAt.IsZero() {
		fmt.Printf("the account ends at %s\n", a.EndsAt.Format(time.RFC3339))
	}
	return nil
}

// takeAccountsBack is for the day on which idp is given up, or gone.
func takeAccountsBack(ctx context.Context) error {
	_, pool, err := open(ctx)
	if err != nil {
		return err
	}
	defer pool.Close()
	done, err := server.Accounts(pool).TakeAllBack(ctx)
	// Also if it stopped in between: nobody sees these passwords again.
	back := 0
	for _, a := range done {
		if a.Password == "" {
			fmt.Printf("%s: left alone, for another account here has this address\n", a.Email)
			continue
		}
		back++
		fmt.Printf("%s: %s\n", a.Email, a.Password)
	}
	fmt.Printf("%d accounts are kept here again; their new passwords are shown once\n", back)
	if err == nil {
		fmt.Println("the connection with idp is gone: take KATALAB_IDP out, if it is set, and start KataLab again")
	}
	return err
}

func serve(ctx context.Context) error {
	cfg, pool, err := open(ctx)
	if err != nil {
		return err
	}
	defer pool.Close()
	cfg.Version = version
	app := webui.Embedded()
	if app == nil {
		slog.Warn("no web app built in; serving the API only")
	}
	stopping, stop := context.WithCancel(context.Background())
	defer stop()
	service, err := server.New(stopping, cfg, pool, app)
	if err != nil {
		return err
	}
	srv := &http.Server{
		Addr:              cfg.Addr,
		Handler:           service,
		ReadHeaderTimeout: 10 * time.Second,
		IdleTimeout:       2 * time.Minute,
	}
	// Shutdown waits for requests, not for streams that stay open.
	srv.RegisterOnShutdown(stop)
	failed := make(chan error, 1)
	go func() { failed <- srv.ListenAndServe() }()
	worked := make(chan struct{})
	go func() { defer close(worked); service.Work(ctx) }()
	slog.Info("katalab is listening", "addr", cfg.Addr, "version", version)
	select {
	case err := <-failed:
		return err
	case <-ctx.Done():
	}
	// Long enough for a delivery that is under way.
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	err = srv.Shutdown(ctx)
	<-worked
	return err
}

// healthcheck asks the local service's /readyz.
func healthcheck(ctx context.Context) error {
	addr := os.Getenv("KATALAB_ADDR")
	if addr == "" {
		addr = ":8820"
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

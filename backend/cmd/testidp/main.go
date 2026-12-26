// Command testidp is an idp for the browser tests (webui/tests/browser/kept.test.ts):
// the one of idp-kit's own tests, with a page to tell it what comes next. It also makes
// a database schema for the KataLab that is connected with it. It is in no image.
//
// It prints one line of JSON and stops when its input ends.
package main

import (
	"context"
	"crypto/rand"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"strings"

	"code.jeanavril.com/jean/idp-kit/go/oidctest"
	"github.com/jackc/pgx/v5"
)

func main() {
	if err := run(context.Background()); err != nil {
		fmt.Fprintln(os.Stderr, "testidp:", err)
		os.Exit(1)
	}
}

func run(ctx context.Context) error {
	db, err := url.Parse(os.Getenv("KATALAB_TEST_DATABASE_URL"))
	if err != nil {
		return errors.New("KATALAB_TEST_DATABASE_URL is no address")
	}
	conn, err := pgx.Connect(ctx, db.String())
	if err != nil {
		return err
	}
	defer func() { _ = conn.Close(ctx) }()
	schema := "t_" + strings.ToLower(rand.Text())
	if _, err := conn.Exec(ctx, "CREATE SCHEMA "+schema); err != nil {
		return err
	}
	q := db.Query()
	q.Set("search_path", schema)
	db.RawQuery = q.Encode()

	idp := oidctest.New()
	defer idp.Close()
	control := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		sub := r.URL.Query().Get("sub")
		switch r.URL.Path {
		case "/line":
			_, _ = io.WriteString(w, idp.Line())
		case "/switches":
			var s oidctest.Switches
			if err := json.NewDecoder(r.Body).Decode(&s); err != nil {
				http.Error(w, err.Error(), http.StatusBadRequest)
				return
			}
			idp.Set(s)
		case "/approve":
			idp.Approve()
		case "/close":
			idp.CloseAccount(sub)
		default:
			http.NotFound(w, r)
		}
	}))
	defer control.Close()

	if err := json.NewEncoder(os.Stdout).Encode(map[string]string{"url": idp.URL, "control": control.URL, "database": db.String()}); err != nil {
		return err
	}
	_, _ = io.Copy(io.Discard, os.Stdin)
	_, err = conn.Exec(ctx, "DROP SCHEMA "+schema+" CASCADE")
	return err
}

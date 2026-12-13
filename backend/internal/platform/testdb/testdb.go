// Package testdb gives each test its own PostgreSQL schema with the
// migrations applied.
package testdb

import (
	"context"
	"crypto/rand"
	"os"
	"strings"
	"testing"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/platform/db"
)

// DefaultURL is the test database of compose.yml.
const DefaultURL = "postgres://katalab:katalab@localhost:5436/katalab_test?sslmode=disable"

// New returns a pool on a fresh schema, dropped when the test ends. Without a
// database the test is skipped, unless KATALAB_TEST_REQUIRE_DB=1 (CI).
func New(t testing.TB) *pgxpool.Pool {
	t.Helper()
	url := os.Getenv("KATALAB_TEST_DATABASE_URL")
	if url == "" {
		url = DefaultURL
	}
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()

	open := func(schema string) *pgxpool.Pool {
		cfg, err := pgxpool.ParseConfig(url)
		if err != nil {
			t.Fatal(err)
		}
		cfg.MaxConns = 4
		if schema != "" {
			cfg.ConnConfig.RuntimeParams["search_path"] = schema
		}
		pool, err := db.Open(ctx, cfg)
		if err != nil {
			if os.Getenv("KATALAB_TEST_REQUIRE_DB") == "1" {
				t.Fatal(err)
			}
			t.Skipf("no test database (%v); start it with `docker compose up -d db`", err)
		}
		return pool
	}

	admin := open("")
	schema := "t_" + strings.ToLower(rand.Text())
	if _, err := admin.Exec(ctx, `CREATE SCHEMA `+schema); err != nil {
		t.Fatal(err)
	}
	pool := open(schema)
	t.Cleanup(func() {
		pool.Close()
		if _, err := admin.Exec(context.Background(), `DROP SCHEMA `+schema+` CASCADE`); err != nil {
			t.Errorf("drop schema: %v", err)
		}
		admin.Close()
	})
	if err := db.Migrate(ctx, pool); err != nil {
		t.Fatal(err)
	}
	return pool
}

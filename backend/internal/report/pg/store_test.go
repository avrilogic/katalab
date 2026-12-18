package pg_test

import (
	"testing"

	"katalab/internal/platform/testdb"
	"katalab/internal/report/pg"
)

func TestCursor(t *testing.T) {
	s, ctx := pg.NewStore(testdb.New(t)), t.Context()
	if c, err := s.Cursor(ctx); c != 0 || err != nil {
		t.Fatalf("at first: %d %v", c, err)
	}
	if err := s.SaveCursor(ctx, 42); err != nil {
		t.Fatal(err)
	}
	if c, err := s.Cursor(ctx); c != 42 || err != nil {
		t.Errorf("after saving: %d %v", c, err)
	}
}

package run_test

import (
	"encoding/json"
	"testing"

	"katalab/internal/run"
)

func raw(s string) json.RawMessage { return json.RawMessage(s) }

func TestReadAndSame(t *testing.T) {
	results, printed := run.Read("debug 1\nM1[0,[1,2]]\nnoise M1[1,true]\nM1[x]\nbye", "M1")
	if results[0] != "[1,2]" || results[1] != "true" || printed != "debug 1\nnoise \nbye" {
		t.Errorf("%v %q", results, printed)
	}
	for _, c := range []struct {
		got, want, typ string
		any, ok        bool
	}{
		{"3", "3", "int", false, true},
		{"3.0", "3", "int", false, false},
		{"null", "[]", "int[]", false, true},
		{"[2,1]", "[1,2]", "int[]", true, true},
		{"[2,1]", "[1,2]", "int[]", false, false},
		{"[[2,1],[0]]", "[[0],[2,1]]", "int[][]", true, true},
		{`"aé"`, `"aé"`, "string", false, true},
		{"x", "1", "int", false, false},
	} {
		if run.Same(raw(c.got), raw(c.want), c.typ, c.any) != c.ok {
			t.Errorf("%s vs %s: want %v", c.got, c.want, c.ok)
		}
	}
}

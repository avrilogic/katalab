package catalogue

import "testing"

func TestEmbedded(t *testing.T) {
	c := Embedded()
	if e, ok := c.Exercise("rustlings/if1"); !ok || e.Language != "rust" || !e.HasTests {
		t.Errorf("if1: %+v", e)
	}
	if e, _ := c.Exercise("rustlings/async1"); len(e.Files) != 3 {
		t.Errorf("async1: %d files", len(e.Files))
	}
	if _, ok := c.Exercise("rustlings/../index"); ok {
		t.Error("found what is no exercise")
	}
}

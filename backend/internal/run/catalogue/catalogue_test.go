package catalogue

import "testing"

func TestEmbedded(t *testing.T) {
	c := Embedded()
	if len(c) != 10 {
		t.Errorf("%d exercises", len(c))
	}
	if e, ok := c.Exercise("rustlings/if1"); !ok || e.Language != "rust" || !e.HasTests {
		t.Errorf("if1: %+v", e)
	}
	if _, ok := c.Exercise("rustlings/../index"); ok {
		t.Error("found what is no exercise")
	}
}

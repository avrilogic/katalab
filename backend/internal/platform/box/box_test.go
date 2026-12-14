package box

import (
	"bytes"
	"testing"
)

func TestBox(t *testing.T) {
	b, err := New("a long random text of the operator")
	if err != nil {
		t.Fatal(err)
	}
	sealed := b.Seal("one", "secret")
	if bytes.Contains(sealed, []byte("secret")) || bytes.Equal(sealed, b.Seal("one", "secret")) {
		t.Error("readable, or the same twice")
	}
	if got, err := b.Open("one", sealed); err != nil || got != "secret" {
		t.Errorf("%q %v", got, err)
	}
	if _, err := b.Open("two", sealed); err == nil {
		t.Error("opened under another name")
	}
	other, _ := New("another text")
	if _, err := other.Open("one", sealed); err == nil {
		t.Error("opened with another secret")
	}
	if _, err := b.Open("one", nil); err == nil {
		t.Error("opened nothing")
	}
}

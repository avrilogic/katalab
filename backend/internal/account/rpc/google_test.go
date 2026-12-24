package rpc

import (
	"errors"
	"fmt"
	"net/http"
	"net/http/httptest"
	"testing"

	"katalab/internal/account"
	"katalab/internal/kernel"
)

// What went wrong goes to the sign-in page as a code, never as a text.
func TestProblemAnswersWithACode(t *testing.T) {
	for _, c := range []struct {
		err  error
		want string
	}{
		{account.ErrNoGoogle, codeOff},
		{account.ErrInterrupted, codeInterrupted},
		{account.ErrUnconfirmed, codeUnconfirmed},
		{account.ErrBadAddress, codeBadAddress},
		{account.ErrOtherGoogle, codeOther},
		{account.ErrClosed, codeClosed},
		{account.ErrNoMail, codeNoMail},
		{account.ErrManyMails, codeManyMails},
		{fmt.Errorf("%w: %w", account.ErrMailFailed, errors.New("no route")), codeMailFailed},
		{fmt.Errorf("%w: %w", kernel.Fail(kernel.Unavailable, "x"), errors.New("no route")), codeOffline},
		{kernel.Fail(kernel.Exists, "x"), codeExists},
		{kernel.Fail(kernel.Forbidden, "a refusal nobody gave a code"), codeFailed},
		{errors.New("x"), codeFailed},
	} {
		w := httptest.NewRecorder()
		problem(w, httptest.NewRequest(http.MethodGet, "/auth/google/callback", nil), c.err)
		if got, want := w.Header().Get("Location"), "/login?problem="+c.want; got != want {
			t.Errorf("%q goes to %q, want %q", c.err, got, want)
		}
	}
}

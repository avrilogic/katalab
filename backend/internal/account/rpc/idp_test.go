package rpc

import (
	"errors"
	"fmt"
	"net/http"
	"net/http/httptest"
	"testing"

	"katalab/internal/account"
	"katalab/internal/account/idp"
	"katalab/internal/kernel"
)

func TestIdpProblemAnswersWithACode(t *testing.T) {
	for _, c := range []struct {
		err  error
		want string
	}{
		{account.ErrNoIdp, idpOff},
		{account.ErrInterrupted, idpInterrupted},
		{fmt.Errorf("%w: %q", account.ErrIdpRefused, "access_denied"), idpRefused},
		{account.ErrIdpUnknown, idpUnknown},
		{account.ErrIdpTaken, idpTaken},
		{account.ErrIdpConnected, idpConnected},
		{account.ErrNoMail, idpNoMail},
		{account.ErrManyMails, idpManyMails},
		{fmt.Errorf("%w: %w", account.ErrMailFailed, errors.New("no route")), idpMailFailed},
		{fmt.Errorf("%w: %w", kernel.Fail(kernel.Unavailable, "x"), errors.New("no route")), idpOffline},
		{errors.New("x"), idpFailed},
	} {
		if got := idpCode(c.err); got != c.want {
			t.Errorf("%q is %s, want %s", c.err, got, c.want)
		}
	}
}

// A provider that is not there leads back to the sign-in page, which says so.
func TestIdpOutOfReach(t *testing.T) {
	gone := httptest.NewServer(http.NotFoundHandler())
	gone.Close()
	for want, s := range map[string]*account.Service{
		"/login?problem=idp_offline": {Idp: idp.New(gone.URL, "katalab", "s", "https://kata.test/auth/idp/callback")},
		"/login?problem=idp_off":     {},
	} {
		mux := http.NewServeMux()
		Handler{Service: s}.IdpRoutes(mux)
		w := httptest.NewRecorder()
		mux.ServeHTTP(w, httptest.NewRequest(http.MethodGet, "/auth/idp/start?next=/rustlings", nil))
		if got := w.Header().Get("Location"); w.Code != http.StatusSeeOther || got != want {
			t.Errorf("%d %q, want %q", w.Code, got, want)
		}
	}
}

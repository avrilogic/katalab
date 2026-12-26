package rpc

import (
	"encoding/base64"
	"encoding/json"
	"errors"
	"log/slog"
	"net/http"
	"net/url"
	"strings"

	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/platform/rpcx"
)

// attemptCookie holds one try to sign in with Google while the browser is
// there. Only the two handlers below read it.
const attemptCookie = "katalab_google"

type attempt struct {
	account.Attempt
	Next string
	// Account is who wants to connect theirs; empty to sign in.
	Account string `json:",omitempty"`
}

// keepAttempt gives the browser a try to keep while it is away.
func (h Handler) keepAttempt(w http.ResponseWriter, cookie string, a attempt, seconds int) error {
	raw, err := json.Marshal(a)
	if err == nil {
		http.SetCookie(w, h.cookie(cookie, base64.RawURLEncoding.EncodeToString(raw), seconds))
	}
	return err
}

// takeAttempt returns the try the browser has kept, and takes it away. Without
// one it is empty, which every provider refuses.
func (h Handler) takeAttempt(w http.ResponseWriter, r *http.Request, cookie string) (a attempt) {
	if c, err := r.Cookie(cookie); err == nil {
		if raw, err := base64.RawURLEncoding.DecodeString(c.Value); err == nil {
			_ = json.Unmarshal(raw, &a)
		}
	}
	http.SetCookie(w, h.cookie(cookie, "", -1))
	return a
}

// GoogleRoutes adds the two addresses of signing in with Google.
func (h Handler) GoogleRoutes(mux *http.ServeMux) {
	mux.HandleFunc("GET /auth/google/start", h.startGoogle)
	mux.HandleFunc("GET /auth/google/callback", h.finishGoogle)
}

func (h Handler) startGoogle(w http.ResponseWriter, r *http.Request) {
	to, a, err := h.Service.BeginGoogle(r.Context())
	if err != nil {
		problem(w, r, err)
		return
	}
	if err := h.keepAttempt(w, attemptCookie, attempt{Attempt: a, Next: r.URL.Query().Get("next")}, 600); err != nil {
		problem(w, r, err)
		return
	}
	http.Redirect(w, r, to, http.StatusSeeOther)
}

func (h Handler) finishGoogle(w http.ResponseWriter, r *http.Request) {
	a, q := h.takeAttempt(w, r, attemptCookie), r.URL.Query()
	if q.Get("error") != "" { // broken off at Google
		http.Redirect(w, r, "/login", http.StatusSeeOther)
		return
	}
	session, proof, err := h.Service.FinishGoogle(r.Context(), a.Attempt, q.Get("state"), q.Get("code"), rpcx.ClientOf(r, h.TrustProxy))
	if err != nil {
		problem(w, r, err)
		return
	}
	if proof != "" {
		http.SetCookie(w, h.cookie(proofCookie, proof, int(account.ProofLength.Seconds())))
		http.Redirect(w, r, "/google?next="+url.QueryEscape(ownPath(a.Next)), http.StatusSeeOther)
		return
	}
	http.SetCookie(w, h.cookie(CookieName, session, int(account.SessionLength.Seconds())))
	http.Redirect(w, r, ownPath(a.Next), http.StatusSeeOther)
}

// ownPath keeps the browser on this site.
func ownPath(next string) string {
	u, err := url.Parse(next)
	if err != nil || u.IsAbs() || u.Host != "" || !strings.HasPrefix(next, "/") || strings.HasPrefix(next, "//") || strings.Contains(next, `\`) {
		return "/"
	}
	return next
}

// Codes of what went wrong. The page has the words for them
// (webui/src/lib/google.ts): a text in the address would let every link put
// its own words on the sign-in page.
const (
	codeOff         = "google_off"
	codeOffline     = "google_offline"
	codeInterrupted = "google_interrupted"
	codeUnconfirmed = "google_unconfirmed"
	codeBadAddress  = "google_bad_address"
	codeOther       = "google_other"
	codeClosed      = "google_closed"
	codeKept        = "google_kept"
	codeIdpSaysNo   = "google_idp_says_no"
	codeExists      = "google_exists"
	codeNoMail      = "google_no_mail"
	codeManyMails   = "google_many_mails"
	codeMailFailed  = "google_mail_failed"
	codeFailed      = "google_failed"
)

func code(err error) string {
	switch {
	case errors.Is(err, account.ErrNoGoogle):
		return codeOff
	case errors.Is(err, account.ErrInterrupted):
		return codeInterrupted
	case errors.Is(err, account.ErrUnconfirmed):
		return codeUnconfirmed
	case errors.Is(err, account.ErrBadAddress):
		return codeBadAddress
	case errors.Is(err, account.ErrOtherGoogle):
		return codeOther
	case errors.Is(err, account.ErrClosed):
		return codeClosed
	case errors.Is(err, account.ErrKeptByIdp):
		return codeKept
	case errors.Is(err, account.ErrIdpSaysNo):
		return codeIdpSaysNo
	case errors.Is(err, account.ErrNoMail):
		return codeNoMail
	case errors.Is(err, account.ErrManyMails):
		return codeManyMails
	case errors.Is(err, account.ErrMailFailed):
		return codeMailFailed
	case kernel.Is(err, kernel.Unavailable):
		return codeOffline
	case kernel.Is(err, kernel.Exists):
		return codeExists
	}
	return codeFailed
}

// problem sends the browser to the sign-in page, which says what went wrong.
func problem(w http.ResponseWriter, r *http.Request, err error) {
	slog.Warn("google sign-in", "err", err)
	http.Redirect(w, r, "/login?problem="+code(err), http.StatusSeeOther)
}

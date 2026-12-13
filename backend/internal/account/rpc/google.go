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
)

// attemptCookie holds one try to sign in with Google while the browser is
// there. Only the two handlers below read it.
const attemptCookie = "katalab_google"

type attempt struct {
	account.Attempt
	Next string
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
	raw, err := json.Marshal(attempt{a, r.URL.Query().Get("next")})
	if err != nil {
		problem(w, r, err)
		return
	}
	http.SetCookie(w, h.cookie(attemptCookie, base64.RawURLEncoding.EncodeToString(raw), 600))
	http.Redirect(w, r, to, http.StatusSeeOther)
}

func (h Handler) finishGoogle(w http.ResponseWriter, r *http.Request) {
	var a attempt
	if c, err := r.Cookie(attemptCookie); err == nil {
		if raw, err := base64.RawURLEncoding.DecodeString(c.Value); err == nil {
			_ = json.Unmarshal(raw, &a) // an empty attempt is refused below
		}
	}
	http.SetCookie(w, h.cookie(attemptCookie, "", -1))
	q := r.URL.Query()
	if q.Get("error") != "" { // broken off at Google
		http.Redirect(w, r, "/login", http.StatusSeeOther)
		return
	}
	_, token, err := h.Service.FinishGoogle(r.Context(), a.Attempt, q.Get("state"), q.Get("code"))
	if err != nil {
		problem(w, r, err)
		return
	}
	http.SetCookie(w, h.cookie(CookieName, token, int(account.SessionLength.Seconds())))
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

// problem sends the browser to the sign-in page, which shows the text.
func problem(w http.ResponseWriter, r *http.Request, err error) {
	text := "Signing in with Google did not work; please try again"
	if ke := (*kernel.Error)(nil); errors.As(err, &ke) {
		text = ke.Msg
	}
	slog.Warn("google sign-in", "err", err)
	http.Redirect(w, r, "/login?problem="+url.QueryEscape(text), http.StatusSeeOther)
}

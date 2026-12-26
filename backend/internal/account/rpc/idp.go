package rpc

import (
	"context"
	"errors"
	"log/slog"
	"net/http"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/platform/rpcx"
)

// Two ways lead to the operator's identity provider and back over the same
// addresses: with a client that is configured by hand, whose attempt is in a cookie
// (spec 014), and over a connection by a line (way.go, spec 015).

const (
	// idpCookie holds one try at the identity provider while the browser is
	// there.
	idpCookie = "katalab_idp"
	// idpProofCookie is the browser's half of the proof that connects an
	// account; the other half is the code in the mail.
	idpProofCookie = "katalab_idp_code"
)

// IdpRoutes adds the addresses of the operator's identity provider: to sign in,
// to connect the account that is signed in, and where both come back.
func (h Handler) IdpRoutes(mux *http.ServeMux) {
	mux.HandleFunc("GET /auth/idp/start", func(w http.ResponseWriter, r *http.Request) {
		if h.Service.Line != nil {
			h.startWay(w, r)
			return
		}
		h.beginIdp(w, r, "/login", attempt{Next: r.URL.Query().Get("next")})
	})
	mux.HandleFunc("GET /auth/idp/connect", func(w http.ResponseWriter, r *http.Request) {
		a, err := h.signedIn(r)
		if err != nil {
			idpProblem(w, r, "/account", err)
			return
		}
		h.beginIdp(w, r, "/account", attempt{Account: a.ID.String()})
	})
	mux.HandleFunc("GET /auth/idp/callback", func(w http.ResponseWriter, r *http.Request) {
		if h.Service.Line != nil {
			h.arrive(w, r)
			return
		}
		h.finishIdp(w, r)
	})
}

// signedIn is the account of the browser that opens a plain address.
func (h Handler) signedIn(r *http.Request) (account.Account, error) {
	c, err := h.Service.Authenticate(r.Context(), valueOf(r, CookieName))
	return c.Account, err
}

func (h Handler) beginIdp(w http.ResponseWriter, r *http.Request, page string, a attempt) {
	to, at, err := h.Service.BeginIdp(r.Context(), a.Account != "")
	if err == nil {
		a.Attempt = at
		err = h.keepAttempt(w, idpCookie, a, int(account.AttemptLength.Seconds()))
	}
	if err != nil {
		idpProblem(w, r, page, err)
		return
	}
	http.Redirect(w, r, to, http.StatusSeeOther)
}

func (h Handler) finishIdp(w http.ResponseWriter, r *http.Request) {
	at, q := h.takeAttempt(w, r, idpCookie), r.URL.Query()
	answer := account.Answer{State: q.Get("state"), Code: q.Get("code"), Issuer: q.Get("iss"), Error: q.Get("error")}
	if at.Account != "" {
		h.connectIdp(w, r, at, answer)
		return
	}
	session, err := h.Service.FinishIdp(r.Context(), at.Attempt, answer)
	if err != nil {
		idpProblem(w, r, "/login", err)
		return
	}
	http.SetCookie(w, h.cookie(CookieName, session, int(account.SessionLength.Seconds())))
	http.Redirect(w, r, ownPath(at.Next), http.StatusSeeOther)
}

func (h Handler) connectIdp(w http.ResponseWriter, r *http.Request, at attempt, answer account.Answer) {
	a, err := h.signedIn(r)
	if err == nil && a.ID.String() != at.Account {
		err = account.ErrInterrupted // somebody else has signed in meanwhile
	}
	var proof string
	if err == nil {
		proof, err = h.Service.ConnectIdp(r.Context(), a, at.Attempt, answer, rpcx.ClientOf(r, h.TrustProxy))
	}
	if err != nil {
		idpProblem(w, r, "/account", err)
		return
	}
	http.SetCookie(w, h.cookie(idpProofCookie, proof, int(account.ProofLength.Seconds())))
	http.Redirect(w, r, "/idp", http.StatusSeeOther)
}

// Codes of what went wrong, as with Google; the words are in
// webui/src/lib/idp.ts.
const (
	idpOff         = "idp_off"
	idpOffline     = "idp_offline"
	idpInterrupted = "idp_interrupted"
	idpRefused     = "idp_refused"
	idpUnknown     = "idp_unknown"
	idpTaken       = "idp_taken"
	idpConnected   = "idp_connected"
	idpNoMail      = "idp_no_mail"
	idpManyMails   = "idp_many_mails"
	idpMailFailed  = "idp_mail_failed"
	idpNotAllowed  = "idp_not_allowed"
	idpFailed      = "idp_failed"
)

func idpCode(err error) string {
	for _, c := range []struct {
		err  error
		code string
	}{
		{account.ErrNoIdp, idpOff},
		{account.ErrInterrupted, idpInterrupted},
		{account.ErrIdpRefused, idpRefused},
		{account.ErrIdpUnknown, idpUnknown},
		{account.ErrIdpTaken, idpTaken},
		{account.ErrIdpConnected, idpConnected},
		{account.ErrNoMail, idpNoMail},
		{account.ErrManyMails, idpManyMails},
		{account.ErrMailFailed, idpMailFailed},
		{account.ErrIdpSaysNo, idpNotAllowed},
	} {
		if errors.Is(err, c.err) {
			return c.code
		}
	}
	if kernel.Is(err, kernel.Unavailable) {
		return idpOffline
	}
	return idpFailed
}

// idpProblem sends the browser to a page that says what went wrong; who has to
// sign in first gets there over the sign-in page.
func idpProblem(w http.ResponseWriter, r *http.Request, page string, err error) {
	slog.Warn("identity provider", "err", err)
	http.Redirect(w, r, page+"?problem="+idpCode(err), http.StatusSeeOther)
}

// ConfirmIdp implements katalabv1connect.AccountServiceHandler.
func (h Handler) ConfirmIdp(ctx context.Context, r *pb.ConfirmIdpRequest) (*pb.ConfirmIdpResponse, error) {
	a, err := h.Service.ConfirmIdp(ctx, me(ctx).Account, cookieOf(ctx, idpProofCookie), r.Code)
	if err != nil {
		return nil, err
	}
	h.setCookie(ctx, idpProofCookie, "", -1)
	return &pb.ConfirmIdpResponse{Account: h.toProto(a)}, nil
}

// DisconnectIdp implements katalabv1connect.AccountServiceHandler.
func (h Handler) DisconnectIdp(ctx context.Context, _ *pb.DisconnectIdpRequest) (*pb.DisconnectIdpResponse, error) {
	a, err := h.Service.DisconnectIdp(ctx, me(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.DisconnectIdpResponse{Account: h.toProto(a)}, nil
}

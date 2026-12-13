// Package rpc serves AccountService and checks the session cookie of every
// other call.
package rpc

import (
	"context"
	"net"
	"net/http"
	"slices"
	"strings"

	"connectrpc.com/connect/v2"

	pb "katalab/gen/katalab/v1"
	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/platform/rpcx"
)

// CookieName is the session cookie.
const CookieName = "katalab_session"

// public are the calls that work without a session. Everything else needs
// one, also a service somebody adds later.
var public = []string{katalabv1connect.AccountServiceSignInProcedure}

// Handler implements katalabv1connect.AccountServiceHandler.
type Handler struct {
	Service *account.Service
	// CookieSecure keeps the cookie off plain HTTP; off only in development.
	CookieSecure bool
	// TrustProxy takes the client's address from X-Forwarded-For; only
	// behind a proxy that sets it.
	TrustProxy bool
}

type signedIn struct {
	account account.Account
	token   string
}

type signedInKey struct{}

func me(ctx context.Context) signedIn { return ctx.Value(signedInKey{}).(signedIn) }

// RequireSession lets a call through only for a signed-in account.
func (h Handler) RequireSession(next connect.ServerFunc) connect.ServerFunc {
	return func(ctx context.Context, spec connect.Spec, stream connect.ServerStream) error {
		if slices.Contains(public, spec.Procedure) {
			return next(ctx, spec, stream)
		}
		var token string
		if info, ok := connect.CallInfoForServerContext(ctx); ok {
			r := http.Request{Header: http.Header{"Cookie": info.RequestHeader().Values("Cookie")}}
			if c, err := r.Cookie(CookieName); err == nil {
				token = c.Value
			}
		}
		a, err := h.Service.Authenticate(ctx, token)
		if err != nil {
			return err
		}
		ctx = context.WithValue(ctx, signedInKey{}, signedIn{a, token})
		return next(rpcx.WithActor(ctx, kernel.Actor{ID: a.ID, Admin: a.Admin}), spec, stream)
	}
}

func (h Handler) setCookie(ctx context.Context, token string, maxAge int) {
	if info, ok := connect.CallInfoForServerContext(ctx); ok {
		c := http.Cookie{
			Name: CookieName, Value: token, Path: "/", MaxAge: maxAge,
			HttpOnly: true, Secure: h.CookieSecure, SameSite: http.SameSiteLaxMode,
		}
		info.ResponseHeader().Add("Set-Cookie", c.String())
	}
}

// client is the caller's network address, for the sign-in throttle.
func (h Handler) client(ctx context.Context) string {
	info, ok := connect.CallInfoForServerContext(ctx)
	if !ok {
		return ""
	}
	if xff := info.RequestHeader().Values("X-Forwarded-For"); h.TrustProxy && len(xff) > 0 {
		// The last entry is the proxy's; earlier ones come from the client.
		hops := strings.Split(xff[len(xff)-1], ",")
		return strings.TrimSpace(hops[len(hops)-1])
	}
	if host, _, err := net.SplitHostPort(info.PeerAddr); err == nil {
		return host
	}
	return info.PeerAddr
}

func toProto(a account.Account) *pb.Account {
	return &pb.Account{Id: a.ID.String(), Email: a.Email, Name: a.Name, IsAdmin: a.Admin, CreatedAt: rpcx.Time(a.CreatedAt)}
}

func (h Handler) SignIn(ctx context.Context, r *pb.SignInRequest) (*pb.SignInResponse, error) {
	a, token, err := h.Service.SignIn(ctx, r.Email, r.Password, h.client(ctx))
	if err != nil {
		return nil, err
	}
	h.setCookie(ctx, token, int(account.SessionLength.Seconds()))
	return &pb.SignInResponse{Account: toProto(a)}, nil
}

func (h Handler) SignOut(ctx context.Context, _ *pb.SignOutRequest) (*pb.SignOutResponse, error) {
	if err := h.Service.SignOut(ctx, me(ctx).token); err != nil {
		return nil, err
	}
	h.setCookie(ctx, "", -1)
	return &pb.SignOutResponse{}, nil
}

func (h Handler) GetMe(ctx context.Context, _ *pb.GetMeRequest) (*pb.GetMeResponse, error) {
	return &pb.GetMeResponse{Account: toProto(me(ctx).account)}, nil
}

func (h Handler) ChangePassword(ctx context.Context, r *pb.ChangePasswordRequest) (*pb.ChangePasswordResponse, error) {
	m := me(ctx)
	if err := h.Service.ChangePassword(ctx, m.account, m.token, r.CurrentPassword, r.NewPassword); err != nil {
		return nil, err
	}
	return &pb.ChangePasswordResponse{}, nil
}

func (h Handler) ListAccounts(ctx context.Context, _ *pb.ListAccountsRequest) (*pb.ListAccountsResponse, error) {
	list, err := h.Service.List(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	res := &pb.ListAccountsResponse{}
	for _, a := range list {
		res.Accounts = append(res.Accounts, toProto(a))
	}
	return res, nil
}

func (h Handler) CreateAccount(ctx context.Context, r *pb.CreateAccountRequest) (*pb.CreateAccountResponse, error) {
	a, password, err := h.Service.CreateBy(ctx, rpcx.Actor(ctx), r.Email, r.Name, r.IsAdmin)
	if err != nil {
		return nil, err
	}
	return &pb.CreateAccountResponse{Account: toProto(a), Password: password}, nil
}

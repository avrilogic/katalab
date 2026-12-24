// Package rpc serves AccountService and checks the session cookie of every
// other call.
package rpc

import (
	"context"
	"net/http"
	"slices"
	"uuid"

	"connectrpc.com/connect/v2"

	pb "katalab/gen/katalab/v1"
	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/platform/rpcx"
)

// CookieName is the session cookie.
const CookieName = "katalab_session"

// GuestCookie recognises a browser without an account. It comes with the
// first run.
const GuestCookie = "katalab_guest"

// proofCookie is the browser's half of the proof that an address belongs to
// a Google account; the other half is the code in the mail.
const proofCookie = "katalab_google_code"

// Who may call what. A call that is in neither list, also of a service
// somebody adds later, needs a session.
var (
	public = []string{
		katalabv1connect.SiteServiceGetSiteProcedure,
		katalabv1connect.AccountServiceSignInProcedure,
		katalabv1connect.AccountServiceRegisterProcedure,
		katalabv1connect.AccountServiceConfirmRegistrationProcedure,
		katalabv1connect.AccountServiceRequestPasswordProcedure,
		katalabv1connect.AccountServiceResetPasswordProcedure,
		// Nobody has a session here yet, or any more; a secret from a mail
		// stands in for it (spec 013).
		katalabv1connect.AccountServiceConfirmGoogleProcedure,
		katalabv1connect.AccountServiceDisconnectGoogleProcedure,
	}
	forGuests = []string{
		katalabv1connect.CourseServiceListCoursesProcedure,
		katalabv1connect.CourseServiceGetExerciseProcedure,
		katalabv1connect.CourseServiceGetSolutionProcedure,
		katalabv1connect.RunServiceCheckSolutionProcedure,
		katalabv1connect.CourseServiceCompleteLessonProcedure,
		katalabv1connect.CourseServiceTickDesignProcedure,
		katalabv1connect.CourseServiceGetDesignExampleProcedure,
		// Who finds a bug should not need an account to say so (spec 012).
		katalabv1connect.ReportServiceSubmitReportProcedure,
	}
	// welcoming are the calls of guests that leave a trace, like solving
	// something; the first of them makes the guest's cookie.
	welcoming = []string{
		katalabv1connect.RunServiceCheckSolutionProcedure,
		katalabv1connect.CourseServiceCompleteLessonProcedure,
		katalabv1connect.CourseServiceTickDesignProcedure,
	}
)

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

// cookieOf returns the value of a call's cookie, empty if there is none.
func cookieOf(ctx context.Context, name string) string {
	info, ok := connect.CallInfoForServerContext(ctx)
	if !ok {
		return ""
	}
	r := http.Request{Header: http.Header{"Cookie": info.RequestHeader().Values("Cookie")}}
	c, err := r.Cookie(name)
	if err != nil {
		return ""
	}
	return c.Value
}

// Authorize finds out who calls and lets them through if they may.
func (h Handler) Authorize(next connect.ServerFunc) connect.ServerFunc {
	return func(ctx context.Context, spec connect.Spec, stream connect.ServerStream) error {
		if slices.Contains(public, spec.Procedure) {
			return next(ctx, spec, stream)
		}
		session, guest := cookieOf(ctx, CookieName), cookieOf(ctx, GuestCookie)
		a, err := h.Service.Authenticate(ctx, session)
		if err == nil {
			ctx = context.WithValue(ctx, signedInKey{}, signedIn{a, session})
			if spec.Procedure == katalabv1connect.CourseServiceAdoptGuestProcedure {
				before, err := h.Service.Guest(ctx, guest)
				if err != nil && !kernel.Is(err, kernel.Unauthenticated) {
					return err
				}
				ctx = rpcx.WithGuest(ctx, before)
			}
			return next(rpcx.WithActor(ctx, kernel.Actor{ID: a.ID, Admin: a.Admin}), spec, stream)
		}
		if !kernel.Is(err, kernel.Unauthenticated) || !slices.Contains(forGuests, spec.Procedure) {
			return err
		}
		actor, err := h.Service.Guest(ctx, guest)
		if err != nil {
			return err
		}
		// Looking around leaves no trace; the first run needs a name.
		if actor.ID == uuid.Nil() && slices.Contains(welcoming, spec.Procedure) {
			var token string
			if actor, token, err = h.Service.Welcome(ctx, h.client(ctx)); err != nil {
				return err
			}
			h.setCookie(ctx, GuestCookie, token, int(account.GuestLength.Seconds()))
		}
		return next(rpcx.WithActor(ctx, actor), spec, stream)
	}
}

// cookie is one that scripts cannot read.
func (h Handler) cookie(name, value string, maxAge int) *http.Cookie {
	return &http.Cookie{
		Name: name, Value: value, Path: "/", MaxAge: maxAge,
		HttpOnly: true, Secure: h.CookieSecure, SameSite: http.SameSiteLaxMode,
	}
}

func (h Handler) setCookie(ctx context.Context, name, value string, maxAge int) {
	if info, ok := connect.CallInfoForServerContext(ctx); ok {
		info.ResponseHeader().Add("Set-Cookie", h.cookie(name, value, maxAge).String())
	}
}

func (h Handler) startSession(ctx context.Context, token string) {
	h.setCookie(ctx, CookieName, token, int(account.SessionLength.Seconds()))
}

func (h Handler) client(ctx context.Context) string { return rpcx.Client(ctx, h.TrustProxy) }

func toProto(a account.Account) *pb.Account {
	return &pb.Account{Id: a.ID.String(), Email: a.Email, Name: a.Name, IsAdmin: a.Admin, CreatedAt: rpcx.Time(a.CreatedAt),
		HasPassword: a.PasswordHash != "", HasGoogle: a.GoogleSub != "", HasIdp: a.Idp != (account.Subject{})}
}

func (h Handler) SignIn(ctx context.Context, r *pb.SignInRequest) (*pb.SignInResponse, error) {
	a, token, err := h.Service.SignIn(ctx, r.Email, r.Password, h.client(ctx))
	if err != nil {
		return nil, err
	}
	h.startSession(ctx, token)
	return &pb.SignInResponse{Account: toProto(a)}, nil
}

func (h Handler) SignOut(ctx context.Context, _ *pb.SignOutRequest) (*pb.SignOutResponse, error) {
	if err := h.Service.SignOut(ctx, me(ctx).token); err != nil {
		return nil, err
	}
	h.setCookie(ctx, CookieName, "", -1)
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

func (h Handler) Register(ctx context.Context, r *pb.RegisterRequest) (*pb.RegisterResponse, error) {
	return &pb.RegisterResponse{}, h.Service.Register(ctx, r.Name, r.Email, r.Password, h.client(ctx))
}

func (h Handler) ConfirmRegistration(ctx context.Context, r *pb.ConfirmRegistrationRequest) (*pb.ConfirmRegistrationResponse, error) {
	a, token, err := h.Service.Confirm(ctx, r.Token)
	if err != nil {
		return nil, err
	}
	h.startSession(ctx, token)
	return &pb.ConfirmRegistrationResponse{Account: toProto(a)}, nil
}

func (h Handler) RequestPassword(ctx context.Context, r *pb.RequestPasswordRequest) (*pb.RequestPasswordResponse, error) {
	return &pb.RequestPasswordResponse{}, h.Service.ForgotPassword(ctx, r.Email, h.client(ctx))
}

func (h Handler) ResetPassword(ctx context.Context, r *pb.ResetPasswordRequest) (*pb.ResetPasswordResponse, error) {
	a, token, err := h.Service.ResetPassword(ctx, r.Token, r.NewPassword)
	if err != nil {
		return nil, err
	}
	h.startSession(ctx, token)
	return &pb.ResetPasswordResponse{Account: toProto(a)}, nil
}

func (h Handler) ConfirmGoogle(ctx context.Context, r *pb.ConfirmGoogleRequest) (*pb.ConfirmGoogleResponse, error) {
	a, token, err := h.Service.ConfirmGoogle(ctx, cookieOf(ctx, proofCookie), r.Code)
	if err != nil {
		return nil, err
	}
	h.setCookie(ctx, proofCookie, "", -1)
	h.startSession(ctx, token)
	return &pb.ConfirmGoogleResponse{Account: toProto(a)}, nil
}

func (h Handler) DisconnectGoogle(ctx context.Context, r *pb.DisconnectGoogleRequest) (*pb.DisconnectGoogleResponse, error) {
	return &pb.DisconnectGoogleResponse{}, h.Service.DisconnectGoogle(ctx, r.Token)
}

func (h Handler) DeleteAccount(ctx context.Context, r *pb.DeleteAccountRequest) (*pb.DeleteAccountResponse, error) {
	if err := h.Service.Delete(ctx, me(ctx).account, r.Email, r.Password); err != nil {
		return nil, err
	}
	h.setCookie(ctx, CookieName, "", -1)
	return &pb.DeleteAccountResponse{}, nil
}

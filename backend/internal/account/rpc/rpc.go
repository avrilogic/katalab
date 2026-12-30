// Package rpc serves AccountService and checks the session cookie of every
// other call.
package rpc

import (
	"context"
	"errors"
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
		// Whoever cannot go on for the moment can always leave.
		katalabv1connect.AccountServiceSignOutProcedure,
		// Somebody came back from idp and is asked something; the cookie of that way
		// stands in for a session (spec 015).
		katalabv1connect.AccountServiceGetNewcomerProcedure,
		katalabv1connect.AccountServiceJoinAsNewcomerProcedure,
		katalabv1connect.AccountServiceLinkNewcomerProcedure,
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

type callerKey struct{}

func me(ctx context.Context) account.Caller { return ctx.Value(callerKey{}).(account.Caller) }

// cookieOf returns the value of a call's cookie, empty if there is none.
func cookieOf(ctx context.Context, name string) string {
	info, ok := connect.CallInfoForServerContext(ctx)
	if !ok {
		return ""
	}
	return valueOf(&http.Request{Header: http.Header{"Cookie": info.RequestHeader().Values("Cookie")}}, name)
}

func valueOf(r *http.Request, name string) string {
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
		c, err := h.Service.Authenticate(ctx, session)
		if err == nil {
			ctx = context.WithValue(ctx, callerKey{}, c)
			if spec.Procedure == katalabv1connect.CourseServiceAdoptGuestProcedure {
				before, err := h.Service.Guest(ctx, guest)
				if err != nil && !kernel.Is(err, kernel.Unauthenticated) {
					return err
				}
				ctx = rpcx.WithGuest(ctx, before)
			}
			ctx = rpcx.WithActor(ctx, c.Actor())
			if spec.StreamType == connect.StreamTypeUnary {
				return next(ctx, spec, stream)
			}
			return h.whileTheyMay(ctx, c, func(ctx context.Context) error { return next(ctx, spec, stream) })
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

// whileTheyMay runs a call that stays open until idp says that they do not go on.
// Then the page hears why, and not only that it has ended.
func (h Handler) whileTheyMay(ctx context.Context, c account.Caller, call func(context.Context) error) error {
	ctx, cancel := context.WithCancelCause(ctx)
	watched := make(chan struct{})
	go func() {
		defer close(watched)
		if err := h.Service.Ends(ctx, c); err != nil {
			cancel(err)
		}
	}()
	err := call(ctx)
	why := context.Cause(ctx)
	cancel(nil)
	<-watched
	if ke := (*kernel.Error)(nil); errors.As(why, &ke) {
		return why
	}
	return err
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

func (h Handler) toProto(a account.Account) *pb.Account {
	return &pb.Account{KeptBy: h.Service.LabelOf(a.KeptBy), EndsAt: rpcx.Time(a.EndsAt), HeldAt: rpcx.Time(a.HeldAt),
		Id: a.ID.String(), Email: a.Email, Name: a.Name, IsAdmin: a.Admin, CreatedAt: rpcx.Time(a.CreatedAt),
		HasPassword: a.PasswordHash != "", HasGoogle: a.GoogleSub != "", HasIdp: a.Idp != (account.Subject{})}
}

func (h Handler) SignIn(ctx context.Context, r *pb.SignInRequest) (*pb.SignInResponse, error) {
	t := account.Typing{Email: r.Email, Password: r.Password, Client: h.client(ctx), Address: rpcx.Address(ctx, h.TrustProxy)}
	if info, ok := connect.CallInfoForServerContext(ctx); ok {
		t.Agent = info.RequestHeader().Get("User-Agent")
	}
	end, err := h.Service.SignIn(ctx, t, ownPath(r.Next))
	if err != nil {
		return nil, err
	}
	if end.Session == "" {
		h.keepWay(ctx, end.Away+end.Newcomer)
		return &pb.SignInResponse{Address: end.Address, Newcomer: end.Newcomer != ""}, nil
	}
	h.startSession(ctx, end.Session)
	return &pb.SignInResponse{Account: h.toProto(end.Account)}, nil
}

func (h Handler) SignOut(ctx context.Context, _ *pb.SignOutRequest) (*pb.SignOutResponse, error) {
	if err := h.Service.SignOut(ctx, cookieOf(ctx, CookieName)); err != nil {
		return nil, err
	}
	h.setCookie(ctx, CookieName, "", -1)
	return &pb.SignOutResponse{}, nil
}

func (h Handler) GetMe(ctx context.Context, _ *pb.GetMeRequest) (*pb.GetMeResponse, error) {
	c := me(ctx)
	return &pb.GetMeResponse{Account: h.toProto(c.Account), Silent: c.Silent}, nil
}

func (h Handler) ChangePassword(ctx context.Context, r *pb.ChangePasswordRequest) (*pb.ChangePasswordResponse, error) {
	address, err := h.Service.ChangePassword(ctx, me(ctx), r.CurrentPassword, r.NewPassword, rpcx.Address(ctx, h.TrustProxy))
	if err != nil {
		return nil, err
	}
	return &pb.ChangePasswordResponse{Address: address}, nil
}

func (h Handler) ListAccounts(ctx context.Context, _ *pb.ListAccountsRequest) (*pb.ListAccountsResponse, error) {
	list, err := h.Service.List(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	res := &pb.ListAccountsResponse{}
	for _, a := range list {
		res.Accounts = append(res.Accounts, h.toProto(a))
	}
	return res, nil
}

func (h Handler) CreateAccount(ctx context.Context, r *pb.CreateAccountRequest) (*pb.CreateAccountResponse, error) {
	a, password, err := h.Service.CreateBy(ctx, rpcx.Actor(ctx), r.Email, r.Name, r.IsAdmin)
	if err != nil {
		return nil, err
	}
	return &pb.CreateAccountResponse{Account: h.toProto(a), Password: password}, nil
}

func (h Handler) DeleteGoneAccounts(ctx context.Context, r *pb.DeleteGoneAccountsRequest) (*pb.DeleteGoneAccountsResponse, error) {
	ids := make([]uuid.UUID, len(r.Ids))
	for i, text := range r.Ids {
		id, err := rpcx.ID(text)
		if err != nil {
			return nil, err
		}
		ids[i] = id
	}
	return &pb.DeleteGoneAccountsResponse{}, h.Service.LetGo(ctx, rpcx.Actor(ctx), ids)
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
	return &pb.ConfirmRegistrationResponse{Account: h.toProto(a)}, nil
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
	return &pb.ResetPasswordResponse{Account: h.toProto(a)}, nil
}

func (h Handler) ConfirmGoogle(ctx context.Context, r *pb.ConfirmGoogleRequest) (*pb.ConfirmGoogleResponse, error) {
	a, token, err := h.Service.ConfirmGoogle(ctx, cookieOf(ctx, proofCookie), r.Code)
	if err != nil {
		return nil, err
	}
	h.setCookie(ctx, proofCookie, "", -1)
	h.startSession(ctx, token)
	return &pb.ConfirmGoogleResponse{Account: h.toProto(a)}, nil
}

func (h Handler) DisconnectGoogle(ctx context.Context, r *pb.DisconnectGoogleRequest) (*pb.DisconnectGoogleResponse, error) {
	return &pb.DisconnectGoogleResponse{}, h.Service.DisconnectGoogle(ctx, r.Token)
}

func (h Handler) DeleteAccount(ctx context.Context, r *pb.DeleteAccountRequest) (*pb.DeleteAccountResponse, error) {
	if err := h.Service.Delete(ctx, me(ctx), r.Email, r.Password); err != nil {
		return nil, err
	}
	h.setCookie(ctx, CookieName, "", -1)
	return &pb.DeleteAccountResponse{}, nil
}

package rpc

import (
	"context"
	"log/slog"
	"net/http"
	"net/url"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/account"
	"katalab/internal/platform/rpcx"
)

// wayCookie holds the token of a way to idp and back. Over https no other host can
// set it: __Host-.
func (h Handler) wayCookie() string {
	if h.CookieSecure {
		return "__Host-katalab_way"
	}
	return "katalab_way"
}

// tokenCookie of a way; an empty token removes it.
func (h Handler) tokenCookie(token string) *http.Cookie {
	if token == "" {
		return h.cookie(h.wayCookie(), "", -1)
	}
	return h.cookie(h.wayCookie(), token, int(account.WayLength.Seconds()))
}

func (h Handler) keepWay(ctx context.Context, token string) {
	c := h.tokenCookie(token)
	h.setCookie(ctx, c.Name, c.Value, c.MaxAge)
}

// startWay sends the browser to idp, to sign in or for a new account.
func (h Handler) startWay(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query()
	signUp, page := q.Get("signup") != "", "/login"
	if signUp {
		page = "/register"
	}
	to, token, err := h.Service.BeginWay(r.Context(), signUp, ownPath(q.Get("next")), rpcx.ClientOf(r, h.TrustProxy))
	if err != nil {
		idpProblem(w, r, page, err)
		return
	}
	http.SetCookie(w, h.tokenCookie(token))
	http.Redirect(w, r, to, http.StatusSeeOther)
}

// arrive takes the browser in that comes back from idp.
func (h Handler) arrive(w http.ResponseWriter, r *http.Request) {
	end, err := h.Service.Arrive(r.Context(), valueOf(r, h.wayCookie()), valueOf(r, CookieName), r.URL.RawQuery)
	if err != nil {
		slog.Error("coming back from idp", "err", err)
		end.Problem = "failed"
	}
	// Good for one return, whatever came of it; whoever is asked something now gets a
	// new one.
	http.SetCookie(w, h.tokenCookie(end.Newcomer+end.TakeBack))
	if end.Session != "" {
		http.SetCookie(w, h.cookie(CookieName, end.Session, int(account.SessionLength.Seconds())))
	}
	to := end.Next
	switch {
	case end.Problem != "":
		q, page := url.Values{"problem": {"idp_" + string(end.Problem)}}, "/account"
		switch end.Wish {
		case account.WishSignUp:
			page = "/register"
		case account.WishSignIn:
			page = "/login"
			if end.Next != "" && end.Next != "/" {
				q.Set("next", end.Next)
			}
		}
		to = page + "?" + q.Encode()
	case end.Newcomer != "":
		to = "/welcome"
	case end.TakeBack != "":
		to = "/account/take-back"
	}
	w.Header().Set("Cache-Control", "no-store")
	http.Redirect(w, r, to, http.StatusSeeOther)
}

func (h Handler) BeginLink(ctx context.Context, r *pb.BeginLinkRequest) (*pb.BeginLinkResponse, error) {
	to, token, err := h.Service.BeginLink(ctx, me(ctx), r.Password, h.client(ctx))
	if err != nil {
		return nil, err
	}
	h.keepWay(ctx, token)
	return &pb.BeginLinkResponse{Address: to}, nil
}

var openings = map[account.Opening]pb.Opening{
	account.OpeningAllowed:   pb.Opening_OPENING_ALLOWED,
	account.OpeningTaken:     pb.Opening_OPENING_TAKEN,
	account.OpeningNoAddress: pb.Opening_OPENING_NO_ADDRESS,
	account.OpeningClosed:    pb.Opening_OPENING_CLOSED,
}

func (h Handler) GetNewcomer(ctx context.Context, _ *pb.GetNewcomerRequest) (*pb.GetNewcomerResponse, error) {
	who, opening, err := h.Service.Newcomer(ctx, cookieOf(ctx, h.wayCookie()))
	if err != nil {
		return nil, err
	}
	return &pb.GetNewcomerResponse{Email: who.Email, Name: who.Name, Opening: openings[opening]}, nil
}

func (h Handler) JoinAsNewcomer(ctx context.Context, _ *pb.JoinAsNewcomerRequest) (*pb.JoinAsNewcomerResponse, error) {
	a, session, next, err := h.Service.JoinAsNewcomer(ctx, cookieOf(ctx, h.wayCookie()))
	if err != nil {
		return nil, err
	}
	h.keepWay(ctx, "")
	h.startSession(ctx, session)
	return &pb.JoinAsNewcomerResponse{Account: h.toProto(a), Next: next}, nil
}

func (h Handler) LinkNewcomer(ctx context.Context, r *pb.LinkNewcomerRequest) (*pb.LinkNewcomerResponse, error) {
	a, session, next, err := h.Service.LinkNewcomer(ctx, cookieOf(ctx, h.wayCookie()), r.Email, r.Password, h.client(ctx))
	if err != nil {
		return nil, err
	}
	h.keepWay(ctx, "")
	h.startSession(ctx, session)
	return &pb.LinkNewcomerResponse{Account: h.toProto(a), Next: next}, nil
}

func (h Handler) BeginMove(ctx context.Context, r *pb.BeginMoveRequest) (*pb.BeginMoveResponse, error) {
	to, token, err := h.Service.BeginMove(ctx, me(ctx), r.Password, h.client(ctx))
	if err != nil {
		return nil, err
	}
	h.keepWay(ctx, token)
	return &pb.BeginMoveResponse{Address: to}, nil
}

func (h Handler) BeginTakeBack(ctx context.Context, _ *pb.BeginTakeBackRequest) (*pb.BeginTakeBackResponse, error) {
	to, token, err := h.Service.BeginTakeBack(ctx, me(ctx), h.client(ctx))
	if err != nil {
		return nil, err
	}
	h.keepWay(ctx, token)
	return &pb.BeginTakeBackResponse{Address: to}, nil
}

func (h Handler) GetTakeBack(ctx context.Context, _ *pb.GetTakeBackRequest) (*pb.GetTakeBackResponse, error) {
	email, err := h.Service.TakingBack(ctx, me(ctx), cookieOf(ctx, h.wayCookie()))
	if err != nil {
		return nil, err
	}
	return &pb.GetTakeBackResponse{Email: email}, nil
}

func (h Handler) TakeBack(ctx context.Context, r *pb.TakeBackRequest) (*pb.TakeBackResponse, error) {
	if err := h.Service.TakeBack(ctx, me(ctx), cookieOf(ctx, h.wayCookie()), r.NewPassword); err != nil {
		return nil, err
	}
	h.keepWay(ctx, "")
	return &pb.TakeBackResponse{}, nil
}

var (
	lineFrom = map[account.LineFrom]pb.LineFrom{
		account.FromNowhere:     pb.LineFrom_LINE_FROM_NOWHERE,
		account.FromPage:        pb.LineFrom_LINE_FROM_PAGE,
		account.FromEnvironment: pb.LineFrom_LINE_FROM_ENVIRONMENT,
		account.FromSettings:    pb.LineFrom_LINE_FROM_SETTINGS,
	}
	states = map[account.ConnectionState]pb.ConnectionState{
		account.ConnectionOff:    pb.ConnectionState_CONNECTION_STATE_OFF,
		account.ConnectionTrying: pb.ConnectionState_CONNECTION_STATE_TRYING,
		account.ConnectionAsking: pb.ConnectionState_CONNECTION_STATE_ASKING,
		account.ConnectionMade:   pb.ConnectionState_CONNECTION_STATE_CONNECTED,
		account.ConnectionBroken: pb.ConnectionState_CONNECTION_STATE_BROKEN,
	}
	troubles = map[account.Trouble]pb.ConnectionTrouble{
		account.TroubleRefused:   pb.ConnectionTrouble_CONNECTION_TROUBLE_REFUSED,
		account.TroubleDeclined:  pb.ConnectionTrouble_CONNECTION_TROUBLE_DECLINED,
		account.TroubleOtherHost: pb.ConnectionTrouble_CONNECTION_TROUBLE_OTHER_HOST,
		account.TroubleNotIdp:    pb.ConnectionTrouble_CONNECTION_TROUBLE_NOT_IDP,
		account.TroubleNotTaken:  pb.ConnectionTrouble_CONNECTION_TROUBLE_NOT_TAKEN,
		account.TroubleElsewhere: pb.ConnectionTrouble_CONNECTION_TROUBLE_ELSEWHERE,
		account.TroubleUnknown:   pb.ConnectionTrouble_CONNECTION_TROUBLE_UNKNOWN,
	}
)

func toConnection(c account.Connection) *pb.Connection {
	return &pb.Connection{
		State: states[c.State], Name: c.Name, Code: c.Code, Link: c.Link, Trouble: troubles[c.Trouble], Reason: c.Reason,
	}
}

func (h Handler) GetConnection(ctx context.Context, _ *pb.GetConnectionRequest) (*pb.GetConnectionResponse, error) {
	from, c, err := h.Service.Connection(rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.GetConnectionResponse{Connection: toConnection(c), LineFrom: lineFrom[from]}, nil
}

func (h Handler) ConnectWithLine(ctx context.Context, r *pb.ConnectWithLineRequest) (*pb.ConnectWithLineResponse, error) {
	c, err := h.Service.Connect(ctx, me(ctx), r.Password, r.Line, h.client(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.ConnectWithLineResponse{Connection: toConnection(c)}, nil
}

func (h Handler) TryLineAgain(ctx context.Context, _ *pb.TryLineAgainRequest) (*pb.TryLineAgainResponse, error) {
	c, err := h.Service.TryLineAgain(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.TryLineAgainResponse{Connection: toConnection(c)}, nil
}

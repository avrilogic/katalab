// Package rpcx is what every Connect service shares: the one place that turns
// errors into Connect codes, and the signed-in actor of a call.
package rpcx

import (
	"context"
	"errors"
	"log/slog"
	"net"
	"net/http"
	"net/netip"
	"strings"
	"time"
	"uuid"

	"connectrpc.com/connect/v2"
	"google.golang.org/protobuf/types/known/timestamppb"

	"katalab/internal/kernel"
)

var codes = map[kernel.Kind]connect.Code{
	kernel.Invalid:         connect.CodeInvalidArgument,
	kernel.NotFound:        connect.CodeNotFound,
	kernel.Unauthenticated: connect.CodeUnauthenticated,
	kernel.Forbidden:       connect.CodePermissionDenied,
	kernel.Exists:          connect.CodeAlreadyExists,
	kernel.Precondition:    connect.CodeFailedPrecondition,
	kernel.Conflict:        connect.CodeAborted,
	kernel.Exhausted:       connect.CodeResourceExhausted,
	kernel.Unavailable:     connect.CodeUnavailable,
}

// MapErrors is the outermost interceptor: handlers return the core's errors
// as they are. A refusal keeps its text; anything else is logged and answered
// without details.
func MapErrors(next connect.ServerFunc) connect.ServerFunc {
	return func(ctx context.Context, spec connect.Spec, stream connect.ServerStream) error {
		err := next(ctx, spec, stream)
		if err == nil {
			return nil
		}
		if ke := (*kernel.Error)(nil); errors.As(err, &ke) {
			if err != error(ke) { // there is a cause the caller does not read
				slog.Warn("refused", "procedure", spec.Procedure, "err", err)
			}
			return connect.NewError(codes[ke.Kind], ke.Msg)
		}
		if ce := (*connect.Error)(nil); errors.As(err, &ce) {
			return err // from Connect itself, e.g. a message that is too large
		}
		if errors.Is(err, context.Canceled) {
			return connect.NewError(connect.CodeCanceled, "canceled")
		}
		slog.Error("request failed", "procedure", spec.Procedure, "err", err)
		return connect.NewError(connect.CodeInternal, "internal error")
	}
}

// Client is the caller's network address, for limits. trustProxy takes it
// from X-Forwarded-For; only behind a proxy that sets it. Of an IPv6 address
// it is the /64, which is what one household gets.
func Client(ctx context.Context, trustProxy bool) string { return household(Address(ctx, trustProxy)) }

// Address is the whole one, for whoever does the counting elsewhere.
func Address(ctx context.Context, trustProxy bool) string {
	info, ok := connect.CallInfoForServerContext(ctx)
	if !ok {
		return ""
	}
	return address(info.PeerAddr, info.RequestHeader().Values("X-Forwarded-For"), trustProxy)
}

// ClientOf is Client for plain HTTP.
func ClientOf(r *http.Request, trustProxy bool) string {
	return household(address(r.RemoteAddr, r.Header.Values("X-Forwarded-For"), trustProxy))
}

func address(peer string, forwarded []string, trustProxy bool) string {
	if trustProxy && len(forwarded) > 0 {
		// The last entry is the proxy's; earlier ones come from the client.
		hops := strings.Split(forwarded[len(forwarded)-1], ",")
		peer = strings.TrimSpace(hops[len(hops)-1])
	} else if host, _, err := net.SplitHostPort(peer); err == nil {
		peer = host
	}
	ip, err := netip.ParseAddr(peer)
	if err != nil {
		return peer
	}
	return ip.Unmap().WithZone("").String()
}

func household(address string) string {
	if ip, err := netip.ParseAddr(address); err == nil && ip.Is6() {
		if p, err := ip.Prefix(64); err == nil {
			return p.String()
		}
	}
	return address
}

type actorKey struct{}

// WithActor puts the signed-in actor into the context.
func WithActor(ctx context.Context, a kernel.Actor) context.Context {
	return context.WithValue(ctx, actorKey{}, a)
}

// Actor returns the signed-in actor. The sign-in interceptor lets no call
// through without one, so a missing actor is a mistake in the wiring.
func Actor(ctx context.Context) kernel.Actor {
	a, ok := ctx.Value(actorKey{}).(kernel.Actor)
	if !ok {
		panic("rpcx: call without an actor")
	}
	return a
}

type guestKey struct{}

// WithGuest puts the guest into the context whom this browser was before
// signing in.
func WithGuest(ctx context.Context, a kernel.Actor) context.Context {
	return context.WithValue(ctx, guestKey{}, a)
}

// Guest returns that guest; the zero actor if there was none.
func Guest(ctx context.Context) kernel.Actor {
	a, _ := ctx.Value(guestKey{}).(kernel.Actor)
	return a
}

// ID parses an id of a request. What is no id cannot exist.
func ID(s string) (uuid.UUID, error) {
	id, err := uuid.Parse(s)
	if err != nil {
		return id, kernel.Fail(kernel.NotFound, "there is nothing with the id %q", s)
	}
	return id, nil
}

// Time converts a time; zero becomes "not set".
func Time(t time.Time) *timestamppb.Timestamp {
	if t.IsZero() {
		return nil
	}
	return timestamppb.New(t)
}

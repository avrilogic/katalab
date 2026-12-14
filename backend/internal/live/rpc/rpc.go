// Package rpc serves LiveService. It translates the hub's events into
// protobuf and decides nothing.
package rpc

import (
	"context"
	"time"

	"connectrpc.com/connect/v2"

	pb "katalab/gen/katalab/v1"
	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/live"
	"katalab/internal/platform/rpcx"
)

const (
	// Heartbeat comes more often than proxies close a quiet connection
	// (nginx: 60 seconds).
	Heartbeat = 25 * time.Second
	// Lifetime of a stream. Then the page comes again and its session is
	// checked again, in case it has ended in the meantime.
	Lifetime = 30 * time.Minute
)

// Handler implements katalabv1connect.LiveServiceHandler.
type Handler struct {
	Hub *live.Hub
	// Heartbeat and Lifetime if not zero; for tests.
	Heartbeat, Lifetime time.Duration
}

var states = map[string]pb.WorkState{
	"untouched": pb.WorkState_WORK_STATE_UNTOUCHED,
	"started":   pb.WorkState_WORK_STATE_STARTED,
	"solved":    pb.WorkState_WORK_STATE_SOLVED,
}

func toProto(e live.Event) *pb.WatchResponse {
	switch {
	case e.Work != nil:
		w := e.Work
		return &pb.WatchResponse{Event: &pb.WatchResponse_Work{Work: &pb.WorkChanged{
			ExerciseId: w.Exercise,
			Work:       &pb.Work{Source: w.Source, Version: w.Version, State: states[w.State], ChangedAt: rpcx.Time(w.ChangedAt)},
		}}}
	}
	return nil
}

// Watch implements katalabv1connect.LiveServiceHandler.
func (h Handler) Watch(ctx context.Context, _ *pb.WatchRequest, stream katalabv1connect.LiveServiceWatchServerStream) error {
	w, err := h.Hub.Watch(rpcx.Actor(ctx))
	if err != nil {
		return err
	}
	defer w.Stop()
	if info, ok := connect.CallInfoForServerContext(ctx); ok {
		// nginx (edgegate) would hold the events back.
		info.ResponseHeader().Set("X-Accel-Buffering", "no")
	}
	beat, life := or(h.Heartbeat, Heartbeat), or(h.Lifetime, Lifetime)
	ctx, cancel := context.WithTimeout(ctx, life)
	defer cancel()
	if err := stream.Send(&pb.WatchResponse{Event: &pb.WatchResponse_Ready{Ready: &pb.LiveReady{}}}); err != nil {
		return err
	}
	ticker := time.NewTicker(beat)
	defer ticker.Stop()
	for {
		var res *pb.WatchResponse
		select {
		case <-ctx.Done():
			// The page closed it, or its time is up.
			return nil
		case e, open := <-w.Events:
			if !open {
				// Fell behind, or the service stops: the page comes again.
				return nil
			}
			res = toProto(e)
		case <-ticker.C:
			res = &pb.WatchResponse{Event: &pb.WatchResponse_Heartbeat{Heartbeat: &pb.LiveHeartbeat{}}}
		}
		if res == nil {
			continue
		}
		if err := stream.Send(res); err != nil {
			return err
		}
	}
}

func or(d, fallback time.Duration) time.Duration {
	if d > 0 {
		return d
	}
	return fallback
}

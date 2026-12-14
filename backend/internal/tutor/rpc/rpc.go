// Package rpc serves TutorService. It translates between protobuf and the
// core and decides nothing.
package rpc

import (
	"context"
	"log/slog"
	"time"
	"uuid"

	"connectrpc.com/connect/v2"

	pb "katalab/gen/katalab/v1"
	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/platform/rpcx"
	"katalab/internal/tutor"
)

// Handler implements katalabv1connect.TutorServiceHandler.
type Handler struct {
	Service *tutor.Service
	// TrustProxy: see rpcx.Client.
	TrustProxy bool
}

var places = map[tutor.Place]pb.TutorPlace{
	tutor.AtError:     pb.TutorPlace_TUTOR_PLACE_ERROR,
	tutor.AtSelection: pb.TutorPlace_TUTOR_PLACE_SELECTION,
	tutor.AtExercise:  pb.TutorPlace_TUTOR_PLACE_EXERCISE,
	tutor.AtQuestion:  pb.TutorPlace_TUTOR_PLACE_QUESTION,
}

func message(m tutor.Message) *pb.TutorMessage {
	return &pb.TutorMessage{
		Id: m.ID.String(), Text: m.Text, Answer: m.Answer, Incomplete: m.Incomplete, Reported: m.Reported, CreatedAt: rpcx.Time(m.CreatedAt),
	}
}

// GetTutor implements katalabv1connect.TutorServiceHandler.
func (h Handler) GetTutor(ctx context.Context, r *pb.GetTutorRequest) (*pb.GetTutorResponse, error) {
	d, err := h.Service.Open(ctx, rpcx.Actor(ctx), r.ExerciseId)
	if err != nil {
		return nil, err
	}
	res := &pb.GetTutorResponse{}
	for _, f := range d.Offers {
		res.Offers = append(res.Offers, &pb.TutorOffer{FunctionId: f.ID, Name: f.Name, Place: places[f.Place]})
	}
	for _, p := range d.AskFor {
		res.AskFor = append(res.AskFor, &pb.TutorRecipient{ProviderId: p.ID.String(), Name: p.Name})
	}
	for _, m := range d.Messages {
		res.Messages = append(res.Messages, message(m))
	}
	return res, nil
}

// AgreeToTutor implements katalabv1connect.TutorServiceHandler.
func (h Handler) AgreeToTutor(ctx context.Context, r *pb.AgreeToTutorRequest) (*pb.AgreeToTutorResponse, error) {
	var ids []uuid.UUID
	for _, s := range r.ProviderIds {
		id, err := rpcx.ID(s)
		if err != nil {
			return nil, err
		}
		ids = append(ids, id)
	}
	return &pb.AgreeToTutorResponse{}, h.Service.Agree(ctx, rpcx.Actor(ctx), ids)
}

// AskTutor implements katalabv1connect.TutorServiceHandler.
func (h Handler) AskTutor(ctx context.Context, r *pb.AskTutorRequest, stream katalabv1connect.TutorServiceAskTutorServerStream) error {
	if info, ok := connect.CallInfoForServerContext(ctx); ok {
		// nginx (edgegate) would hold the words back.
		info.ResponseHeader().Set("X-Accel-Buffering", "no")
	}
	arrived, first := time.Now(), time.Time{}
	m, err := h.Service.Ask(ctx, rpcx.Actor(ctx), rpcx.Client(ctx, h.TrustProxy), r.ExerciseId, r.FunctionId, tutor.Question{
		Text: r.Question, Source: r.Source, Verdict: r.Verdict, Output: r.Output, First: int(r.FirstLine), Last: int(r.LastLine),
	}, tutor.Events{
		Asked: func(m tutor.Message) error {
			return stream.Send(&pb.AskTutorResponse{Event: &pb.AskTutorResponse_Question{Question: message(m)}})
		},
		Words: func(w string) error {
			if first.IsZero() {
				first = time.Now()
			}
			return stream.Send(&pb.AskTutorResponse{Event: &pb.AskTutorResponse_Text{Text: w}})
		},
	})
	// Never the question, the code or the answer.
	log := slog.With("exercise", r.ExerciseId, "function", r.FunctionId, "ms", time.Since(arrived).Milliseconds())
	if err != nil {
		log.Info("tutor without answer", "reason", err)
		return err
	}
	log.Info("tutor", "first_word_ms", first.Sub(arrived).Milliseconds(), "incomplete", m.Incomplete)
	return stream.Send(&pb.AskTutorResponse{Event: &pb.AskTutorResponse_Answer{Answer: message(m)}})
}

// ClearTutor implements katalabv1connect.TutorServiceHandler.
func (h Handler) ClearTutor(ctx context.Context, r *pb.ClearTutorRequest) (*pb.ClearTutorResponse, error) {
	return &pb.ClearTutorResponse{}, h.Service.Clear(ctx, rpcx.Actor(ctx), r.ExerciseId)
}

// ReportTutor implements katalabv1connect.TutorServiceHandler.
func (h Handler) ReportTutor(ctx context.Context, r *pb.ReportTutorRequest) (*pb.ReportTutorResponse, error) {
	id, err := rpcx.ID(r.MessageId)
	if err != nil {
		return nil, err
	}
	return &pb.ReportTutorResponse{}, h.Service.Report(ctx, rpcx.Actor(ctx), id)
}

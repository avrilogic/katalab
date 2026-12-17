// Package rpc serves PracticeService. It translates between protobuf and the
// core and decides nothing.
package rpc

import (
	"context"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/platform/rpcx"
	"katalab/internal/practice"
)

// Handler implements katalabv1connect.PracticeServiceHandler.
type Handler struct{ Service *practice.Service }

var steps = map[practice.Step]pb.ConceptStep{
	practice.New:      pb.ConceptStep_CONCEPT_STEP_NEW,
	practice.Learning: pb.ConceptStep_CONCEPT_STEP_LEARNING,
	practice.Solid:    pb.ConceptStep_CONCEPT_STEP_SOLID,
	practice.Mastered: pb.ConceptStep_CONCEPT_STEP_MASTERED,
}

var certainties = map[practice.Certainty]pb.Certainty{
	practice.Low:    pb.Certainty_CERTAINTY_LOW,
	practice.Medium: pb.Certainty_CERTAINTY_MEDIUM,
	practice.High:   pb.Certainty_CERTAINTY_HIGH,
}

// GetConceptMap implements katalabv1connect.PracticeServiceHandler.
func (h Handler) GetConceptMap(ctx context.Context, _ *pb.GetConceptMapRequest) (*pb.GetConceptMapResponse, error) {
	o, err := h.Service.Map(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	res := &pb.GetConceptMapResponse{Gains: o.Gains}
	for _, l := range o.Levels {
		res.Levels = append(res.Levels, &pb.ConceptLevel{
			ConceptId: l.Concept, Step: steps[l.Step], Value: l.Value, Certainty: certainties[l.Certainty],
			LastPractice: rpcx.Time(l.LastPractice), Fading: l.Fading, Reasons: l.Reasons,
		})
	}
	return res, nil
}

// ResetConcept implements katalabv1connect.PracticeServiceHandler.
func (h Handler) ResetConcept(ctx context.Context, r *pb.ResetConceptRequest) (*pb.ResetConceptResponse, error) {
	return &pb.ResetConceptResponse{}, h.Service.Reset(ctx, rpcx.Actor(ctx), r.ConceptId)
}

// NoteHint implements katalabv1connect.PracticeServiceHandler.
func (h Handler) NoteHint(ctx context.Context, r *pb.NoteHintRequest) (*pb.NoteHintResponse, error) {
	return &pb.NoteHintResponse{}, h.Service.Hinted(ctx, rpcx.Actor(ctx), r.ExerciseId)
}

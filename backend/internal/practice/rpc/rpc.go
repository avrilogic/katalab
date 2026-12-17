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

func profileOf(p practice.Profile) *pb.Profile {
	importance := map[string]int32{}
	for a, i := range p.Importance {
		importance[a] = int32(i)
	}
	return &pb.Profile{Importance: importance, Minutes: int32(p.Minutes), Language: string(p.Language), Streak: p.Streak}
}

// GetProfile implements katalabv1connect.PracticeServiceHandler.
func (h Handler) GetProfile(ctx context.Context, _ *pb.GetProfileRequest) (*pb.GetProfileResponse, error) {
	p, err := h.Service.Profile(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.GetProfileResponse{Profile: profileOf(p), Saved: p.Saved(), Version: p.Version}, nil
}

// SaveProfile implements katalabv1connect.PracticeServiceHandler.
func (h Handler) SaveProfile(ctx context.Context, r *pb.SaveProfileRequest) (*pb.SaveProfileResponse, error) {
	p := practice.Profile{Importance: map[string]int{}, Version: r.Version}
	if in := r.Profile; in != nil {
		for a, i := range in.Importance {
			p.Importance[a] = int(i)
		}
		p.Minutes, p.Language, p.Streak = int(in.Minutes), practice.Language(in.Language), in.Streak
	}
	v, err := h.Service.SaveProfile(ctx, rpcx.Actor(ctx), p)
	if err != nil {
		return nil, err
	}
	return &pb.SaveProfileResponse{Version: v}, nil
}

var kinds = map[practice.EntryKind]pb.TodayKind{
	practice.ExerciseEntry:  pb.TodayKind_TODAY_KIND_EXERCISE,
	practice.ExplainerEntry: pb.TodayKind_TODAY_KIND_EXPLAINER,
}

var whys = map[practice.Why]pb.TodayWhy{
	practice.Start:   pb.TodayWhy_TODAY_WHY_START,
	practice.Path:    pb.TodayWhy_TODAY_WHY_PATH,
	practice.Gap:     pb.TodayWhy_TODAY_WHY_GAP,
	practice.Explain: pb.TodayWhy_TODAY_WHY_EXPLAIN,
	practice.Stretch: pb.TodayWhy_TODAY_WHY_STRETCH,
	practice.More:    pb.TodayWhy_TODAY_WHY_MORE,
	practice.Again:   pb.TodayWhy_TODAY_WHY_REVIEW,
}

var states = map[practice.State]pb.TodayState{
	practice.Open:   pb.TodayState_TODAY_STATE_OPEN,
	practice.Done:   pb.TodayState_TODAY_STATE_DONE,
	practice.NotNow: pb.TodayState_TODAY_STATE_NOT_NOW,
	practice.Easy:   pb.TodayState_TODAY_STATE_TOO_EASY,
}

func todayOf(l practice.Listed) *pb.Today {
	d := l.Day.Data()
	t := &pb.Today{Day: d.Day, Minutes: int32(l.Minutes), Note: d.Note, Version: d.Version, Streak: int32(l.Streak), DoneToday: l.DoneToday}
	for _, e := range d.Entries {
		t.Entries = append(t.Entries, &pb.TodayEntry{
			Kind: kinds[e.Kind], Target: e.Target, Why: whys[e.Why], Reason: e.Reason, Concepts: e.Concepts,
			Minutes: int32(e.Minutes), State: states[e.State], ReviewFor: e.For,
		})
	}
	return t
}

// GetToday implements katalabv1connect.PracticeServiceHandler.
func (h Handler) GetToday(ctx context.Context, r *pb.GetTodayRequest) (*pb.GetTodayResponse, error) {
	l, err := h.Service.Today(ctx, rpcx.Actor(ctx), r.Day)
	if err != nil {
		return nil, err
	}
	return &pb.GetTodayResponse{Today: todayOf(l)}, nil
}

// ChangeTodayEntry implements katalabv1connect.PracticeServiceHandler.
func (h Handler) ChangeTodayEntry(ctx context.Context, r *pb.ChangeTodayEntryRequest) (*pb.ChangeTodayEntryResponse, error) {
	to := practice.State("")
	for s, p := range states {
		if p == r.State {
			to = s
		}
	}
	l, err := h.Service.ChangeEntry(ctx, rpcx.Actor(ctx), r.Day, int(r.Index), to, r.Version)
	if err != nil {
		return nil, err
	}
	return &pb.ChangeTodayEntryResponse{Today: todayOf(l)}, nil
}

// AddTodayEntry implements katalabv1connect.PracticeServiceHandler.
func (h Handler) AddTodayEntry(ctx context.Context, r *pb.AddTodayEntryRequest) (*pb.AddTodayEntryResponse, error) {
	l, err := h.Service.More(ctx, rpcx.Actor(ctx), r.Day, r.Version)
	if err != nil {
		return nil, err
	}
	return &pb.AddTodayEntryResponse{Today: todayOf(l)}, nil
}

// GetPracticeSettings implements katalabv1connect.PracticeServiceHandler.
func (h Handler) GetPracticeSettings(ctx context.Context, _ *pb.GetPracticeSettingsRequest) (*pb.GetPracticeSettingsResponse, error) {
	list, err := h.Service.Intervals(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	res := &pb.GetPracticeSettingsResponse{}
	for _, n := range list {
		res.Intervals = append(res.Intervals, int32(n))
	}
	return res, nil
}

// SavePracticeSettings implements katalabv1connect.PracticeServiceHandler.
func (h Handler) SavePracticeSettings(ctx context.Context, r *pb.SavePracticeSettingsRequest) (*pb.SavePracticeSettingsResponse, error) {
	list := make([]int, len(r.Intervals))
	for i, n := range r.Intervals {
		list[i] = int(n)
	}
	return &pb.SavePracticeSettingsResponse{}, h.Service.SaveIntervals(ctx, rpcx.Actor(ctx), list)
}

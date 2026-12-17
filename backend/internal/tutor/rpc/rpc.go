// Package rpc serves TutorService. It translates between protobuf and the
// core and decides nothing.
package rpc

import (
	"context"
	"log/slog"
	"slices"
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
	tutor.AtSolved:    pb.TutorPlace_TUTOR_PLACE_SOLVED,
	tutor.AtForYou:    pb.TutorPlace_TUTOR_PLACE_FOR_YOU,
	tutor.AtReview:    pb.TutorPlace_TUTOR_PLACE_DESIGN_REVIEW,
}

func message(m tutor.Message) *pb.TutorMessage {
	out := &pb.TutorMessage{
		Id: m.ID.String(), Text: m.Text, Answer: m.Answer, Incomplete: m.Incomplete, Reported: m.Reported, CreatedAt: rpcx.Time(m.CreatedAt),
		ChangeLost: m.Parts.ChangeLost, ReviewLost: m.Parts.ReviewLost, Diagram: diagram(m.Parts.Diagram),
	}
	if r := m.Parts.Review; r != nil {
		out.Review = &pb.TutorReview{Done: r.Done}
		for _, p := range r.Points {
			out.Review.Points = append(out.Review.Points, &pb.TutorReviewPoint{Id: p.ID, State: p.State, Text: p.Text, Point: p.Point, Must: p.Must, Lesson: p.Lesson})
		}
	}
	if c := m.Parts.Change; c != nil {
		out.Change = &pb.TutorChange{Check: checks[c.Check]}
		for _, e := range c.Edits {
			out.Change.Edits = append(out.Change.Edits, &pb.TutorEdit{
				FirstLine: int32(e.First), Old: e.Old, New: e.New, Before: e.Before, After: e.After,
			})
		}
	}
	for _, p := range m.Parts.Pictures {
		out.Pictures = append(out.Pictures, picture(p))
	}
	return out
}

func diagram(d *tutor.Diagram) *pb.TutorDiagram {
	if d == nil {
		return nil
	}
	out := &pb.TutorDiagram{}
	for _, b := range d.Boxes {
		out.Boxes = append(out.Boxes, &pb.DiagramBox{Id: b.ID, Kind: b.Kind, Label: b.Label, Db: b.DB, X: b.X, Y: b.Y, Capacity: b.Capacity, Latency: b.Latency})
	}
	for _, a := range d.Arrows {
		out.Arrows = append(out.Arrows, &pb.DiagramArrow{From: a.From, To: a.To, Label: a.Label})
	}
	return out
}

var checks = map[tutor.Check]pb.TutorCheck{
	"":           pb.TutorCheck_TUTOR_CHECK_UNSPECIFIED,
	tutor.Passed: pb.TutorCheck_TUTOR_CHECK_PASSED,
	tutor.Failed: pb.TutorCheck_TUTOR_CHECK_FAILED,
}

var blockStates = map[string]pb.TutorBlockState{
	"live":  pb.TutorBlockState_TUTOR_BLOCK_STATE_LIVE,
	"freed": pb.TutorBlockState_TUTOR_BLOCK_STATE_FREED,
	"lost":  pb.TutorBlockState_TUTOR_BLOCK_STATE_LOST,
}

func picture(p tutor.Picture) *pb.TutorPicture {
	out := &pb.TutorPicture{Title: p.Title, Saved: p.Saved}
	switch {
	case p.Bytes != nil:
		b := &pb.TutorBytes{Note: p.Bytes.Note}
		for _, r := range p.Bytes.Rows {
			row := &pb.TutorByteRow{Label: r.Label}
			for _, c := range r.Cells {
				row.Cells = append(row.Cells, &pb.TutorByteCell{Text: c.Text, Of: c.Of})
			}
			b.Rows = append(b.Rows, row)
		}
		out.Kind = &pb.TutorPicture_Bytes{Bytes: b}
	case p.Sequence != nil:
		s := &pb.TutorSequence{Parties: p.Sequence.Parties}
		at := func(name string) int32 { return int32(slices.Index(p.Sequence.Parties, name)) }
		for _, m := range p.Sequence.Messages {
			s.Messages = append(s.Messages, &pb.TutorSignal{From: at(m.From), To: at(m.To), Text: m.Text, Bad: m.Bad})
		}
		out.Kind = &pb.TutorPicture_Sequence{Sequence: s}
	case p.Flow != nil:
		f := &pb.TutorFlow{}
		at := func(id string) int32 {
			return int32(slices.IndexFunc(p.Flow.Nodes, func(n tutor.Node) bool { return n.ID == id }))
		}
		for _, n := range p.Flow.Nodes {
			f.Nodes = append(f.Nodes, &pb.TutorNode{Text: n.Text, Choice: n.Choice})
		}
		for _, e := range p.Flow.Edges {
			f.Edges = append(f.Edges, &pb.TutorEdge{From: at(e.From), To: at(e.To), Text: e.Text})
		}
		out.Kind = &pb.TutorPicture_Flow{Flow: f}
	case p.Page != nil:
		out.Kind = &pb.TutorPicture_Page{Page: &pb.TutorPage{Href: p.Page.Href}}
	case p.Lives != nil:
		l := &pb.TutorLives{FirstLine: int32(p.Lives.FirstLine), Code: p.Lives.Code, TroubleLine: int32(p.Lives.TroubleLine), Trouble: p.Lives.Trouble}
		for _, v := range p.Lives.Values {
			l.Lives = append(l.Lives, &pb.TutorLife{Name: v.Name, FirstLine: int32(v.First), LastLine: int32(v.Last), Borrows: v.Borrows})
		}
		out.Kind = &pb.TutorPicture_Lives{Lives: l}
	case p.Memory != nil:
		m := &pb.TutorMemory{}
		for _, s := range p.Memory.Steps {
			step := &pb.TutorMemoryStep{Line: int32(s.Line), Text: s.Text}
			for _, f := range s.Stack {
				frame := &pb.TutorFrame{Name: f.Name}
				for _, v := range f.Variables {
					to := v.To
					if to == tutor.Gone || v.Frame > 0 {
						to = ""
					}
					frame.Variables = append(frame.Variables, &pb.TutorVariable{Name: v.Name, Value: v.Value, To: to, Dangling: v.To == tutor.Gone, Moved: v.Moved, ToFrame: int32(v.Frame), ToVariable: int32(v.Row)})
				}
				step.Stack = append(step.Stack, frame)
			}
			for _, b := range s.Heap {
				step.Heap = append(step.Heap, &pb.TutorBlock{Id: b.ID, Cells: b.Cells, State: blockStates[b.State]})
			}
			m.Steps = append(m.Steps, step)
		}
		out.Kind = &pb.TutorPicture_Memory{Memory: m}
	}
	return out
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
		Checking: func() error {
			return stream.Send(&pb.AskTutorResponse{Event: &pb.AskTutorResponse_Checking{Checking: &pb.TutorChecking{}}})
		},
	})
	// Never the question, the code or the answer.
	log := slog.With("exercise", r.ExerciseId, "function", r.FunctionId, "ms", time.Since(arrived).Milliseconds())
	if err != nil {
		log.Info("tutor without answer", "reason", err)
		return err
	}
	log.Info("tutor", "first_word_ms", first.Sub(arrived).Milliseconds(), "incomplete", m.Incomplete,
		"change", changeWord(m.Parts), "pictures", len(m.Parts.Pictures), "review", reviewWord(m.Parts))
	return stream.Send(&pb.AskTutorResponse{Event: &pb.AskTutorResponse_Answer{Answer: message(m)}})
}

// reviewWord says for the log how a review went.
func reviewWord(p tutor.Parts) string {
	switch {
	case p.ReviewLost:
		return "lost"
	case p.Review == nil:
		return "none"
	case p.Review.Done:
		return "done"
	}
	return "open"
}

// changeWord says for the log how a change went.
func changeWord(p tutor.Parts) string {
	switch {
	case p.ChangeLost:
		return "lost"
	case p.Change == nil:
		return "none"
	case p.Change.Check == "":
		return "not run"
	}
	return string(p.Change.Check)
}

// ClearTutor implements katalabv1connect.TutorServiceHandler.
func (h Handler) ClearTutor(ctx context.Context, r *pb.ClearTutorRequest) (*pb.ClearTutorResponse, error) {
	return &pb.ClearTutorResponse{}, h.Service.Clear(ctx, rpcx.Actor(ctx), r.ExerciseId)
}

// KeepTutorPicture implements katalabv1connect.TutorServiceHandler.
func (h Handler) KeepTutorPicture(ctx context.Context, r *pb.KeepTutorPictureRequest) (*pb.KeepTutorPictureResponse, error) {
	id, err := rpcx.ID(r.MessageId)
	if err != nil {
		return nil, err
	}
	return &pb.KeepTutorPictureResponse{}, h.Service.Keep(ctx, rpcx.Actor(ctx), id, int(r.Index))
}

// ReportTutor implements katalabv1connect.TutorServiceHandler.
func (h Handler) ReportTutor(ctx context.Context, r *pb.ReportTutorRequest) (*pb.ReportTutorResponse, error) {
	id, err := rpcx.ID(r.MessageId)
	if err != nil {
		return nil, err
	}
	return &pb.ReportTutorResponse{}, h.Service.Report(ctx, rpcx.Actor(ctx), id)
}

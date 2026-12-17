// Package rpc serves CourseService. It translates between protobuf and the
// core and decides nothing.
package rpc

import (
	"context"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/course"
	"katalab/internal/platform/rpcx"
)

// Handler implements katalabv1connect.CourseServiceHandler.
type Handler struct{ Service *course.Service }

var states = map[course.State]pb.WorkState{
	course.Untouched: pb.WorkState_WORK_STATE_UNTOUCHED,
	course.Started:   pb.WorkState_WORK_STATE_STARTED,
	course.Solved:    pb.WorkState_WORK_STATE_SOLVED,
}

func toProto(w *course.Work) *pb.Work {
	d := w.Data()
	return &pb.Work{Source: d.Source, Version: d.Version, State: states[w.State()], ChangedAt: rpcx.Time(d.ChangedAt)}
}

// ListCourses implements katalabv1connect.CourseServiceHandler.
func (h Handler) ListCourses(ctx context.Context, _ *pb.ListCoursesRequest) (*pb.ListCoursesResponse, error) {
	o, err := h.Service.Overview(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	res := &pb.ListCoursesResponse{LatestCourseId: o.Latest}
	for _, a := range o.Areas {
		res.Areas = append(res.Areas, &pb.Area{Id: a.ID, Name: a.Name, About: a.About})
	}
	for _, k := range o.Concepts {
		res.Concepts = append(res.Concepts, &pb.Concept{Id: k.ID, Name: k.Name, AreaId: k.Area, Explanation: k.Explanation})
	}
	for _, x := range o.Explainers {
		res.Explainers = append(res.Explainers, &pb.ExplainerTags{Id: x.ID, Concepts: x.Concepts})
	}
	for _, c := range o.Courses {
		pc := &pb.Course{
			Id: c.ID, Name: c.Name, Description: c.Description, Language: c.Language,
			Origin: c.Origin, License: c.License, Credits: c.Credits, ContinueExerciseId: o.Continue[c.ID], Kind: c.Kind,
			Languages: o.Languages[c.ID],
		}
		for _, l := range c.Lessons {
			pl := &pb.Lesson{Id: l.ID, Name: l.Name, Requires: l.Requires}
			if c.Kind == "problems" {
				pl.Intro = l.Intro
			}
			for _, e := range l.Exercises {
				pl.Exercises = append(pl.Exercises, &pb.ExerciseSummary{
					Id: e.ID, Name: e.Name, Description: e.Description, State: states[o.States[e.ID]], Concepts: e.Concepts,
					Difficulty: difficulty(e),
				})
			}
			pc.Lessons = append(pc.Lessons, pl)
		}
		res.Courses = append(res.Courses, pc)
	}
	return res, nil
}

// GetExercise implements katalabv1connect.CourseServiceHandler.
func (h Handler) GetExercise(ctx context.Context, r *pb.GetExerciseRequest) (*pb.GetExerciseResponse, error) {
	actor := rpcx.Actor(ctx)
	e, w, err := h.Service.Open(ctx, actor, r.Id)
	if err != nil {
		return nil, err
	}
	var problem *pb.ProblemInfo
	if p := e.Problem; p != nil {
		solved, err := h.Service.SolvedIn(ctx, actor, e)
		if err != nil {
			return nil, err
		}
		problem = &pb.ProblemInfo{Id: p.ID, Difficulty: p.Difficulty, Classic: p.Classic, Limits: p.Limits, Languages: p.Languages, SolvedIn: solved}
		for _, x := range p.Examples {
			problem.Examples = append(problem.Examples, &pb.ProblemExample{Input: x.Input, Expected: x.Expected, Explanation: x.Explanation})
		}
	}
	return &pb.GetExerciseResponse{
		Exercise: &pb.Exercise{
			Problem: problem,
			Id:      e.ID, Name: e.Name, Language: e.Language, Description: e.Description, Hint: e.Hint, Intro: e.Intro, Source: e.Source,
			Concepts: e.Concepts,
		},
		Work: toProto(w),
	}, nil
}

// SaveWork implements katalabv1connect.CourseServiceHandler.
func (h Handler) SaveWork(ctx context.Context, r *pb.SaveWorkRequest) (*pb.SaveWorkResponse, error) {
	w, err := h.Service.Save(ctx, rpcx.Actor(ctx), r.ExerciseId, r.Source, r.Version)
	if err != nil {
		return nil, err
	}
	return &pb.SaveWorkResponse{Work: toProto(w)}, nil
}

// GetSolution implements katalabv1connect.CourseServiceHandler.
func (h Handler) GetSolution(ctx context.Context, r *pb.GetSolutionRequest) (*pb.GetSolutionResponse, error) {
	s, explanation, err := h.Service.Solution(ctx, rpcx.Actor(ctx), r.ExerciseId)
	if err != nil {
		return nil, err
	}
	return &pb.GetSolutionResponse{Source: s, Explanation: explanation}, nil
}

// AdoptGuest implements katalabv1connect.CourseServiceHandler.
func (h Handler) AdoptGuest(ctx context.Context, _ *pb.AdoptGuestRequest) (*pb.AdoptGuestResponse, error) {
	n, err := h.Service.Adopt(ctx, rpcx.Actor(ctx), rpcx.Guest(ctx))
	if err != nil {
		return nil, err
	}
	return &pb.AdoptGuestResponse{Solved: int32(n)}, nil
}

func difficulty(e course.Exercise) string {
	if e.Problem == nil {
		return ""
	}
	return e.Problem.Difficulty
}

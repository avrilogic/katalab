package rpc

import (
	"context"
	"uuid"

	pb "katalab/gen/katalab/v1"
	"katalab/internal/platform/rpcx"
	"katalab/internal/tutor"
)

// Admin implements katalabv1connect.TutorAdminServiceHandler.
type Admin struct{ Service *tutor.Service }

var kinds = map[tutor.Kind]pb.TutorProviderKind{
	tutor.Anthropic: pb.TutorProviderKind_TUTOR_PROVIDER_KIND_ANTHROPIC,
	tutor.OpenAI:    pb.TutorProviderKind_TUTOR_PROVIDER_KIND_OPENAI,
}

// back finds the core's word; what is unknown becomes empty, which the core
// refuses.
func back[K ~string, V comparable](m map[K]V, v V) (none K) {
	for k, w := range m {
		if w == v {
			return k
		}
	}
	return none
}

// optionalID of a request; empty is the zero id.
func optionalID(s string) (uuid.UUID, error) {
	if s == "" {
		return uuid.Nil(), nil
	}
	return rpcx.ID(s)
}

func idText(id uuid.UUID) string {
	if id == uuid.Nil() {
		return ""
	}
	return id.String()
}

func sums(list []tutor.Sum) (out []*pb.TutorSum) {
	for _, s := range list {
		out = append(out, &pb.TutorSum{Name: s.Name, Cost: s.Cost, Answers: int32(s.Answers)})
	}
	return out
}

// GetTutorAdmin implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) GetTutorAdmin(ctx context.Context, _ *pb.GetTutorAdminRequest) (*pb.GetTutorAdminResponse, error) {
	set, books, pictures, err := h.Service.Administration(ctx, rpcx.Actor(ctx))
	if err != nil {
		return nil, err
	}
	res := &pb.GetTutorAdminResponse{
		Settings: &pb.TutorSettings{
			Enabled: set.Settings.Enabled, PerMinute: int32(set.Settings.PerMinute), PerDay: int32(set.Settings.PerDay),
			PerAddressDay: int32(set.Settings.PerAddressDay), DayBudget: set.Settings.DayBudget, MonthBudget: set.Settings.MonthBudget,
			ReviewWeight: int32(set.Settings.ReviewWeight),
		},
		CostToday: books.Today, CostMonth: books.Month,
		Days: sums(books.Days), ByFunction: sums(books.Functions), ByModel: sums(books.Models),
		AllowedUrls: h.Service.Allowed,
	}
	for _, p := range set.Providers {
		res.Providers = append(res.Providers, &pb.TutorProvider{
			Id: p.ID.String(), Name: p.Name, Kind: kinds[p.Kind], Url: p.URL, HasKey: len(p.SealedKey) > 0, Enabled: p.Enabled,
		})
	}
	for _, m := range set.Models {
		res.Models = append(res.Models, &pb.TutorModel{
			Id: m.ID.String(), ProviderId: m.ProviderID.String(), Name: m.Name, InputPrice: m.Price.Input, CachedPrice: m.Price.Cached,
			OutputPrice: m.Price.Output, Effort: m.Effort, Enabled: m.Enabled,
		})
	}
	for _, f := range set.AllFunctions() {
		original := tutor.Original(f.ID)
		res.Functions = append(res.Functions, &pb.TutorFunction{
			Id: f.ID, Name: f.Name, Place: places[f.Place], Instructions: f.Instructions, Original: original, Former: f.Former,
			ModelId: idText(f.Model), SecondModelId: idText(f.Second), MaxOutput: int32(f.MaxOutput), AdminsOnly: f.AdminsOnly,
			Enabled: f.Enabled, BuiltIn: original != "", MayChange: f.MayChange, MayDraw: f.MayDraw,
		})
	}
	for _, a := range books.Accounts {
		res.Accounts = append(res.Accounts, &pb.TutorAccountSum{
			AccountId: a.ID.String(), Email: a.Email, Cost: a.Cost, Answers: int32(a.Answers), Blocked: a.Blocked,
		})
	}
	for _, p := range pictures {
		res.Pictures = append(res.Pictures, &pb.TutorSavedPicture{
			Id: p.ID.String(), ExerciseId: p.ExerciseID, Language: p.Language, About: p.About, Picture: picture(p.Picture), Data: p.Picture.Data(),
			Published: p.Published, Shown: int32(p.Shown), CreatedAt: rpcx.Time(p.CreatedAt),
		})
	}
	for _, r := range books.Reports {
		res.Reports = append(res.Reports, &pb.TutorReport{
			MessageId: r.ID.String(), ExerciseId: r.ExerciseID, Question: r.Question, Answer: r.Text, CreatedAt: rpcx.Time(r.CreatedAt),
		})
	}
	return res, nil
}

// SaveTutorSettings implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) SaveTutorSettings(ctx context.Context, r *pb.SaveTutorSettingsRequest) (*pb.SaveTutorSettingsResponse, error) {
	s := r.GetSettings()
	return &pb.SaveTutorSettingsResponse{}, h.Service.SaveSettings(ctx, rpcx.Actor(ctx), tutor.Settings{
		Enabled: s.GetEnabled(), PerMinute: int(s.GetPerMinute()), PerDay: int(s.GetPerDay()), PerAddressDay: int(s.GetPerAddressDay()),
		ReviewWeight: int(s.GetReviewWeight()),
		DayBudget:    s.GetDayBudget(), MonthBudget: s.GetMonthBudget(),
	})
}

// SaveTutorProvider implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) SaveTutorProvider(ctx context.Context, r *pb.SaveTutorProviderRequest) (*pb.SaveTutorProviderResponse, error) {
	p := r.GetProvider()
	id, err := optionalID(p.GetId())
	if err != nil {
		return nil, err
	}
	id, err = h.Service.SaveProvider(ctx, rpcx.Actor(ctx), tutor.Provider{
		ID: id, Name: p.GetName(), Kind: back(kinds, p.GetKind()), URL: p.GetUrl(), Enabled: p.GetEnabled(),
	}, r.Key)
	return &pb.SaveTutorProviderResponse{Id: idText(id)}, err
}

// DeleteTutorProvider implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) DeleteTutorProvider(ctx context.Context, r *pb.DeleteTutorProviderRequest) (*pb.DeleteTutorProviderResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	return &pb.DeleteTutorProviderResponse{}, h.Service.DeleteProvider(ctx, rpcx.Actor(ctx), id)
}

// SaveTutorModel implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) SaveTutorModel(ctx context.Context, r *pb.SaveTutorModelRequest) (*pb.SaveTutorModelResponse, error) {
	m := r.GetModel()
	id, err := optionalID(m.GetId())
	if err != nil {
		return nil, err
	}
	provider, err := rpcx.ID(m.GetProviderId())
	if err != nil {
		return nil, err
	}
	id, err = h.Service.SaveModel(ctx, rpcx.Actor(ctx), tutor.Model{
		ID: id, ProviderID: provider, Name: m.GetName(), Effort: m.GetEffort(), Enabled: m.GetEnabled(),
		Price: tutor.Price{Input: m.GetInputPrice(), Cached: m.GetCachedPrice(), Output: m.GetOutputPrice()},
	})
	return &pb.SaveTutorModelResponse{Id: idText(id)}, err
}

// DeleteTutorModel implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) DeleteTutorModel(ctx context.Context, r *pb.DeleteTutorModelRequest) (*pb.DeleteTutorModelResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	return &pb.DeleteTutorModelResponse{}, h.Service.DeleteModel(ctx, rpcx.Actor(ctx), id)
}

// SaveTutorFunction implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) SaveTutorFunction(ctx context.Context, r *pb.SaveTutorFunctionRequest) (*pb.SaveTutorFunctionResponse, error) {
	f := r.GetFunction()
	model, err := optionalID(f.GetModelId())
	if err != nil {
		return nil, err
	}
	second, err := optionalID(f.GetSecondModelId())
	if err != nil {
		return nil, err
	}
	id, err := h.Service.SaveFunction(ctx, rpcx.Actor(ctx), tutor.Function{
		ID: f.GetId(), Name: f.GetName(), Place: back(places, f.GetPlace()), Instructions: f.GetInstructions(), Model: model, Second: second,
		MaxOutput: int(f.GetMaxOutput()), AdminsOnly: f.GetAdminsOnly(), Enabled: f.GetEnabled(),
		MayChange: f.GetMayChange(), MayDraw: f.GetMayDraw(),
	})
	return &pb.SaveTutorFunctionResponse{Id: id}, err
}

// DeleteTutorFunction implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) DeleteTutorFunction(ctx context.Context, r *pb.DeleteTutorFunctionRequest) (*pb.DeleteTutorFunctionResponse, error) {
	return &pb.DeleteTutorFunctionResponse{}, h.Service.DeleteFunction(ctx, rpcx.Actor(ctx), r.Id)
}

// TryTutor implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) TryTutor(ctx context.Context, r *pb.TryTutorRequest) (*pb.TryTutorResponse, error) {
	model, err := rpcx.ID(r.ModelId)
	if err != nil {
		return nil, err
	}
	m, cost, err := h.Service.Try(ctx, rpcx.Actor(ctx), tutor.Trial{
		Model: model, Instructions: r.Instructions, Exercise: r.ExerciseId, Source: r.Source, Question: r.Question, MaxOutput: int(r.MaxOutput),
		MayChange: r.MayChange, MayDraw: r.MayDraw,
	})
	return &pb.TryTutorResponse{Text: m.Text, Cost: cost, Message: message(m)}, err
}

// SaveTutorPicture implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) SaveTutorPicture(ctx context.Context, r *pb.SaveTutorPictureRequest) (*pb.SaveTutorPictureResponse, error) {
	id, err := optionalID(r.Id)
	if err != nil {
		return nil, err
	}
	id, err = h.Service.SavePicture(ctx, rpcx.Actor(ctx), id, r.About, r.Language, r.Data, r.Published)
	return &pb.SaveTutorPictureResponse{Id: idText(id)}, err
}

// DeleteTutorPicture implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) DeleteTutorPicture(ctx context.Context, r *pb.DeleteTutorPictureRequest) (*pb.DeleteTutorPictureResponse, error) {
	id, err := rpcx.ID(r.Id)
	if err != nil {
		return nil, err
	}
	return &pb.DeleteTutorPictureResponse{}, h.Service.DeletePicture(ctx, rpcx.Actor(ctx), id)
}

// BlockFromTutor implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) BlockFromTutor(ctx context.Context, r *pb.BlockFromTutorRequest) (*pb.BlockFromTutorResponse, error) {
	id, err := rpcx.ID(r.AccountId)
	if err != nil {
		return nil, err
	}
	return &pb.BlockFromTutorResponse{}, h.Service.Block(ctx, rpcx.Actor(ctx), id, r.Blocked)
}

// DismissTutorReport implements katalabv1connect.TutorAdminServiceHandler.
func (h Admin) DismissTutorReport(ctx context.Context, r *pb.DismissTutorReportRequest) (*pb.DismissTutorReportResponse, error) {
	id, err := rpcx.ID(r.MessageId)
	if err != nil {
		return nil, err
	}
	return &pb.DismissTutorReportResponse{}, h.Service.Dismiss(ctx, rpcx.Actor(ctx), id)
}

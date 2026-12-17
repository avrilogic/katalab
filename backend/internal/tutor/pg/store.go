// Package pg stores what the tutor needs in PostgreSQL. The SQL is in
// query.sql, sqlc writes the code that runs it; this file translates between
// that and the core.
package pg

import (
	"context"
	"encoding/json"
	"errors"
	"time"
	"uuid"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/kernel"
	"katalab/internal/tutor"
)

// Store implements tutor.Store.
type Store struct {
	db *pgxpool.Pool
	q  *Queries
}

var _ tutor.Store = Store{}

// NewStore returns a store on the pool.
func NewStore(db *pgxpool.Pool) Store { return Store{db: db, q: New(db)} }

func (s Store) tx(ctx context.Context, do func(*Queries) error) error {
	return pgx.BeginFunc(ctx, s.db, func(tx pgx.Tx) error { return do(s.q.WithTx(tx)) })
}

// broken reports whether err is this violation of PostgreSQL.
func broken(err error, code string) bool {
	var pe *pgconn.PgError
	return errors.As(err, &pe) && pe.Code == code
}

const foreignKey = "23503"

func settings(r TutorSetting) tutor.Settings {
	return tutor.Settings{
		Enabled: r.Enabled, PerMinute: int(r.PerMinute), PerDay: int(r.PerDay), PerAddressDay: int(r.PerAddressDay),
		DayBudget: r.DayBudget, MonthBudget: r.MonthBudget, Warned: r.Warned, ReviewWeight: int(r.ReviewWeight),
	}
}

func idOf(p *uuid.UUID) uuid.UUID {
	if p == nil {
		return uuid.Nil()
	}
	return *p
}

func optional(id uuid.UUID) *uuid.UUID {
	if id == uuid.Nil() {
		return nil
	}
	return &id
}

// Set implements tutor.Store.
func (s Store) Set(ctx context.Context) (set tutor.Set, err error) {
	err = pgx.BeginTxFunc(ctx, s.db, pgx.TxOptions{IsoLevel: pgx.RepeatableRead, AccessMode: pgx.ReadOnly}, func(tx pgx.Tx) error {
		q := s.q.WithTx(tx)
		r, err := q.GetSettings(ctx)
		if err != nil {
			return err
		}
		set.Settings = settings(r)
		providers, err := q.ListProviders(ctx)
		if err != nil {
			return err
		}
		for _, p := range providers {
			set.Providers = append(set.Providers, tutor.Provider{
				ID: p.ID, Name: p.Name, Kind: tutor.Kind(p.Kind), URL: p.Url, SealedKey: p.SealedKey, Enabled: p.Enabled,
			})
		}
		models, err := q.ListModels(ctx)
		if err != nil {
			return err
		}
		for _, m := range models {
			set.Models = append(set.Models, tutor.Model{
				ID: m.ID, ProviderID: m.ProviderID, Name: m.Name, Effort: m.Effort, Enabled: m.Enabled,
				Price: tutor.Price{Input: m.InputPrice, Cached: m.CachedPrice, Output: m.OutputPrice},
			})
		}
		functions, err := q.ListFunctions(ctx)
		for _, f := range functions {
			set.Functions = append(set.Functions, tutor.Function{
				ID: f.ID, Name: f.Name, Place: tutor.Place(f.Place), Instructions: f.Instructions, Former: f.Former,
				Model: idOf(f.ModelID), Second: idOf(f.SecondModelID), MaxOutput: int(f.MaxOutput), AdminsOnly: f.AdminsOnly, Enabled: f.Enabled,
				MayChange: f.MayChange, MayDraw: f.MayDraw,
			})
		}
		return err
	})
	return set, err
}

// Agreed implements tutor.Store.
func (s Store) Agreed(ctx context.Context, actor kernel.Actor) ([]uuid.UUID, error) {
	return s.q.ListAgreed(ctx, actor.ID)
}

// Agree implements tutor.Store.
func (s Store) Agree(ctx context.Context, actor kernel.Actor, providers []uuid.UUID, now time.Time) error {
	return s.q.Agree(ctx, AgreeParams{AccountID: actor.ID, AgreedAt: now, ProviderIds: providers})
}

// Messages implements tutor.Store.
func (s Store) Messages(ctx context.Context, actor kernel.Actor, exercise string) ([]tutor.Message, error) {
	rows, err := s.q.ListMessages(ctx, ListMessagesParams{AccountID: actor.ID, ExerciseID: exercise})
	list := make([]tutor.Message, len(rows))
	for i, r := range rows {
		list[i] = tutor.Message{
			ID: r.ID, ExerciseID: r.ExerciseID, Text: r.Text, Answer: r.Answer, Incomplete: r.Incomplete, Reported: r.Reported, CreatedAt: r.CreatedAt,
		}
		if perr := json.Unmarshal(r.Parts, &list[i].Parts); perr != nil {
			return nil, perr
		}
	}
	return list, err
}

// AddMessage implements tutor.Store.
func (s Store) AddMessage(ctx context.Context, actor kernel.Actor, m tutor.Message) error {
	parts, err := json.Marshal(m.Parts)
	if err != nil {
		return err
	}
	return s.q.InsertMessage(ctx, InsertMessageParams{
		Parts: parts,
		ID:    m.ID, AccountID: actor.ID, ExerciseID: m.ExerciseID, Text: m.Text, Answer: m.Answer, Incomplete: m.Incomplete, CreatedAt: m.CreatedAt,
	})
}

// Message implements tutor.Store.
func (s Store) Message(ctx context.Context, actor kernel.Actor, id uuid.UUID) (tutor.Message, error) {
	r, err := s.q.GetMessage(ctx, GetMessageParams{ID: id, AccountID: actor.ID})
	if errors.Is(err, pgx.ErrNoRows) {
		return tutor.Message{}, kernel.Fail(kernel.NotFound, "there is no such answer")
	}
	m := tutor.Message{ID: r.ID, ExerciseID: r.ExerciseID, Text: r.Text, Answer: true, Incomplete: r.Incomplete, Reported: r.Reported, CreatedAt: r.CreatedAt}
	if err == nil {
		err = json.Unmarshal(r.Parts, &m.Parts)
	}
	return m, err
}

// Pictures implements tutor.Store.
func (s Store) Pictures(ctx context.Context, publishedOnly bool) ([]tutor.SavedPicture, error) {
	rows, err := s.q.ListPictures(ctx, publishedOnly)
	list := make([]tutor.SavedPicture, len(rows))
	for i, r := range rows {
		list[i] = tutor.SavedPicture{
			ID: r.ID, ExerciseID: r.ExerciseID, Language: r.Language, About: r.About, Published: r.Published, Shown: int(r.Shown), CreatedAt: r.CreatedAt,
		}
		if perr := json.Unmarshal(r.Picture, &list[i].Picture); perr != nil {
			return nil, perr
		}
	}
	return list, err
}

// AddPicture implements tutor.Store.
func (s Store) AddPicture(ctx context.Context, p tutor.SavedPicture, message uuid.UUID, position int) error {
	data, err := json.Marshal(p.Picture)
	if err != nil {
		return err
	}
	return s.q.InsertPicture(ctx, InsertPictureParams{
		ID: p.ID, MessageID: message, Position: int32(position), ExerciseID: p.ExerciseID, Language: p.Language, About: p.About,
		Picture: data, Published: p.Published, CreatedAt: p.CreatedAt,
	})
}

// SavePicture implements tutor.Store.
func (s Store) SavePicture(ctx context.Context, p tutor.SavedPicture) error {
	data, err := json.Marshal(p.Picture)
	if err != nil {
		return err
	}
	n, err := s.q.SavePicture(ctx, SavePictureParams{ID: p.ID, Language: p.Language, About: p.About, Picture: data, Published: p.Published})
	if err == nil && n == 0 {
		return kernel.Fail(kernel.NotFound, "there is no such picture")
	}
	return err
}

// DeletePicture implements tutor.Store.
func (s Store) DeletePicture(ctx context.Context, id uuid.UUID) error {
	return s.q.DeletePicture(ctx, id)
}

// Shown implements tutor.Store.
func (s Store) Shown(ctx context.Context, id uuid.UUID) error { return s.q.CountShown(ctx, id) }

// Clear implements tutor.Store.
func (s Store) Clear(ctx context.Context, actor kernel.Actor, exercise string) error {
	return s.q.DeleteMessages(ctx, DeleteMessagesParams{AccountID: actor.ID, ExerciseID: exercise})
}

// Report implements tutor.Store.
func (s Store) Report(ctx context.Context, actor kernel.Actor, id uuid.UUID) error {
	n, err := s.q.ReportMessage(ctx, ReportMessageParams{ID: id, AccountID: actor.ID})
	if err == nil && n == 0 {
		return kernel.Fail(kernel.NotFound, "there is no such answer")
	}
	return err
}

// Reserve implements tutor.Store. The lock on the settings makes one wait for
// the other.
func (s Store) Reserve(ctx context.Context, actor kernel.Actor, u tutor.Usage, from tutor.Since, allow func(tutor.Settings, tutor.Spent) error) error {
	return s.tx(ctx, func(q *Queries) error {
		set, err := q.LockSettings(ctx)
		if err != nil {
			return err
		}
		b, err := spent(ctx, q, actor, from)
		if err != nil {
			return err
		}
		if err := allow(settings(set), b); err != nil {
			return err
		}
		return q.InsertUsage(ctx, InsertUsageParams{
			ID: u.ID, AccountID: &actor.ID, Function: u.Function, Model: u.Model, Cost: u.Cost, Again: u.Again, CreatedAt: u.At,
			Weight: int32(max(1, u.Weight)),
		})
	})
}

func spent(ctx context.Context, q *Queries, actor kernel.Actor, from tutor.Since) (tutor.Spent, error) {
	asked, err := q.CountQuestions(ctx, CountQuestionsParams{AccountID: &actor.ID, Minute: from.Minute, Day: from.Day})
	if err != nil {
		return tutor.Spent{}, err
	}
	cost, err := q.SumCost(ctx, SumCostParams{Day: from.Day, Month: from.Month})
	if err != nil {
		return tutor.Spent{}, err
	}
	blocked, err := q.IsBlocked(ctx, actor.ID)
	return tutor.Spent{Minute: int(asked.Minute), Day: int(asked.Day), Today: cost.Today, Month: cost.Month, Blocked: blocked}, err
}

// Spent implements tutor.Store.
func (s Store) Spent(ctx context.Context, actor kernel.Actor, from tutor.Since) (b tutor.Spent, err error) {
	err = s.tx(ctx, func(q *Queries) error {
		b, err = spent(ctx, q, actor, from)
		return err
	})
	return b, err
}

// Settle implements tutor.Store.
func (s Store) Settle(ctx context.Context, id uuid.UUID, cost int64, month time.Time) (sum int64, err error) {
	err = s.tx(ctx, func(q *Queries) error {
		if err := q.SetCost(ctx, SetCostParams{ID: id, Cost: cost}); err != nil {
			return err
		}
		r, err := q.SumCost(ctx, SumCostParams{Day: month, Month: month})
		sum = r.Month
		return err
	})
	return sum, err
}

// Warned implements tutor.Store.
func (s Store) Warned(ctx context.Context, month string) (bool, error) {
	n, err := s.q.SetWarned(ctx, month)
	return n == 1, err
}

// Forget implements tutor.Store.
func (s Store) Forget(ctx context.Context, before time.Time) error {
	return s.tx(ctx, func(q *Queries) error {
		return errors.Join(q.ForgetMessages(ctx, before), q.ForgetPersons(ctx, before))
	})
}

// SaveSettings implements tutor.Store.
func (s Store) SaveSettings(ctx context.Context, v tutor.Settings) error {
	return s.q.SaveSettings(ctx, SaveSettingsParams{
		Enabled: v.Enabled, PerMinute: int32(v.PerMinute), PerDay: int32(v.PerDay), PerAddressDay: int32(v.PerAddressDay),
		DayBudget: v.DayBudget, MonthBudget: v.MonthBudget, ReviewWeight: int32(v.ReviewWeight),
	})
}

// SaveProvider implements tutor.Store.
func (s Store) SaveProvider(ctx context.Context, p tutor.Provider, moved bool) error {
	if p.SealedKey == nil {
		p.SealedKey = []byte{}
	}
	return s.tx(ctx, func(q *Queries) error {
		if moved {
			if err := q.EndAgreements(ctx, p.ID); err != nil {
				return err
			}
		}
		return q.SaveProvider(ctx, SaveProviderParams{
			ID: p.ID, Name: p.Name, Kind: string(p.Kind), Url: p.URL, SealedKey: p.SealedKey, Enabled: p.Enabled,
		})
	})
}

// DeleteProvider implements tutor.Store.
func (s Store) DeleteProvider(ctx context.Context, id uuid.UUID) error {
	err := s.q.DeleteProvider(ctx, id)
	if broken(err, foreignKey) {
		return kernel.Fail(kernel.Precondition, "this provider still has models; delete them first")
	}
	return err
}

// SaveModel implements tutor.Store.
func (s Store) SaveModel(ctx context.Context, m tutor.Model) error {
	return s.q.SaveModel(ctx, SaveModelParams{
		ID: m.ID, ProviderID: m.ProviderID, Name: m.Name, InputPrice: m.Price.Input, CachedPrice: m.Price.Cached, OutputPrice: m.Price.Output,
		Effort: m.Effort, Enabled: m.Enabled,
	})
}

// DeleteModel implements tutor.Store.
func (s Store) DeleteModel(ctx context.Context, id uuid.UUID) error {
	err := s.q.DeleteModel(ctx, id)
	if broken(err, foreignKey) {
		return kernel.Fail(kernel.Precondition, "a function uses this model; choose another one there first")
	}
	return err
}

// SaveFunction implements tutor.Store.
func (s Store) SaveFunction(ctx context.Context, f tutor.Function) error {
	if f.Former == nil {
		f.Former = []string{}
	}
	return s.q.SaveFunction(ctx, SaveFunctionParams{
		ID: f.ID, Name: f.Name, Place: string(f.Place), Instructions: f.Instructions, Former: f.Former,
		ModelID: optional(f.Model), SecondModelID: optional(f.Second), MaxOutput: int32(f.MaxOutput), AdminsOnly: f.AdminsOnly, Enabled: f.Enabled,
		MayChange: f.MayChange, MayDraw: f.MayDraw,
	})
}

// DeleteFunction implements tutor.Store.
func (s Store) DeleteFunction(ctx context.Context, id string) error {
	return s.q.DeleteFunction(ctx, id)
}

// Block implements tutor.Store.
func (s Store) Block(ctx context.Context, account uuid.UUID, blocked bool) error {
	if blocked {
		return s.q.BlockAccount(ctx, account)
	}
	return s.q.UnblockAccount(ctx, account)
}

// Dismiss implements tutor.Store.
func (s Store) Dismiss(ctx context.Context, message uuid.UUID) error {
	return s.q.DismissMessage(ctx, message)
}

// Books implements tutor.Store.
func (s Store) Books(ctx context.Context, from time.Time, at tutor.Since) (b tutor.Books, err error) {
	cost, err := s.q.SumCost(ctx, SumCostParams{Day: at.Day, Month: at.Month})
	if err != nil {
		return b, err
	}
	b.Today, b.Month = cost.Today, cost.Month
	days, err := s.q.SumDays(ctx, from)
	if err != nil {
		return b, err
	}
	for _, r := range days {
		b.Days = append(b.Days, tutor.Sum{Name: r.Name, Cost: r.Cost, Answers: int(r.Answers)})
	}
	functions, err := s.q.SumFunctions(ctx, from)
	if err != nil {
		return b, err
	}
	for _, r := range functions {
		b.Functions = append(b.Functions, tutor.Sum{Name: r.Name, Cost: r.Cost, Answers: int(r.Answers)})
	}
	models, err := s.q.SumModels(ctx, from)
	if err != nil {
		return b, err
	}
	for _, r := range models {
		b.Models = append(b.Models, tutor.Sum{Name: r.Name, Cost: r.Cost, Answers: int(r.Answers)})
	}
	accounts, err := s.q.SumAccounts(ctx, from)
	if err != nil {
		return b, err
	}
	for _, r := range accounts {
		b.Accounts = append(b.Accounts, tutor.AccountSum{ID: r.ID, Email: r.Email, Cost: r.Cost, Answers: int(r.Answers), Blocked: r.Blocked})
	}
	reports, err := s.q.ListReports(ctx)
	for _, r := range reports {
		var parts tutor.Parts
		if perr := json.Unmarshal(r.Parts, &parts); perr != nil {
			return b, perr
		}
		b.Reports = append(b.Reports, tutor.Report{Question: r.Question, Message: tutor.Message{
			Parts: parts,
			ID:    r.ID, ExerciseID: r.ExerciseID, Text: r.Text, Answer: true, Incomplete: r.Incomplete, Reported: true, CreatedAt: r.CreatedAt,
		}})
	}
	return b, err
}

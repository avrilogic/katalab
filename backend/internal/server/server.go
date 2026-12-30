// Package server puts the pieces together. It is the only package that knows
// every module and its adapters.
package server

import (
	"context"
	"fmt"
	"io/fs"
	"log/slog"
	"net/http"
	"strings"
	"time"
	"uuid"

	idpkit "code.jeanavril.com/jean/idp-kit/go"
	"code.jeanavril.com/jean/idp-kit/go/channel"
	"connectrpc.com/connect/v2"
	"connectrpc.com/connect/v2/connecthttp"
	"github.com/jackc/pgx/v5/pgxpool"

	pb "katalab/gen/katalab/v1"
	"katalab/gen/katalab/v1/katalabv1connect"
	"katalab/internal/account"
	"katalab/internal/account/google"
	"katalab/internal/account/idp"
	"katalab/internal/account/line"
	accountpg "katalab/internal/account/pg"
	accountrpc "katalab/internal/account/rpc"
	"katalab/internal/course"
	coursecatalogue "katalab/internal/course/catalogue"
	coursepg "katalab/internal/course/pg"
	courserpc "katalab/internal/course/rpc"
	"katalab/internal/kernel"
	"katalab/internal/live"
	liverpc "katalab/internal/live/rpc"
	"katalab/internal/mail"
	mailpg "katalab/internal/mail/pg"
	mailrpc "katalab/internal/mail/rpc"
	"katalab/internal/mail/smtp"
	"katalab/internal/notification"
	notificationidp "katalab/internal/notification/idp"
	notificationpg "katalab/internal/notification/pg"
	notificationrpc "katalab/internal/notification/rpc"
	"katalab/internal/platform/box"
	"katalab/internal/platform/config"
	"katalab/internal/platform/paper"
	"katalab/internal/platform/password"
	"katalab/internal/platform/rpcx"
	"katalab/internal/platform/site"
	"katalab/internal/platform/webui"
	"katalab/internal/practice"
	practicecatalogue "katalab/internal/practice/catalogue"
	practicepg "katalab/internal/practice/pg"
	practicerpc "katalab/internal/practice/rpc"
	"katalab/internal/report"
	reportpg "katalab/internal/report/pg"
	"katalab/internal/report/postgate"
	reportrpc "katalab/internal/report/rpc"
	"katalab/internal/run"
	"katalab/internal/run/catalogue"
	"katalab/internal/run/harness"
	runrpc "katalab/internal/run/rpc"
	"katalab/internal/tutor"
	tutorpg "katalab/internal/tutor/pg"
	"katalab/internal/tutor/provider"
	tutorrpc "katalab/internal/tutor/rpc"
)

// now cuts to microseconds, the precision PostgreSQL stores.
func now() time.Time { return time.Now().UTC().Truncate(time.Microsecond) }

// Accounts wires the account module; the command line uses it alone.
func Accounts(db *pgxpool.Pool) *account.Service {
	return account.New(accountpg.NewStore(db), password.New(), now, uuid.NewV7)
}

// mails wires the mail module (docu/mail.md). What there is to tell goes through
// news, which asks people how they want it.
func mails(cfg config.Config, db *pgxpool.Pool, house paper.House) (*mail.Service, error) {
	s := &mail.Service{
		Store: mailpg.NewStore(db), Test: testLetter(house), Now: now, NewID: uuid.NewV7,
		Settings: mail.Settings{Configured: cfg.SMTPHost != "", Host: cfg.SMTPHost, From: cfg.MailFrom},
	}
	if cfg.SMTPHost == "" {
		return s, nil
	}
	sender, err := smtp.New(smtp.Settings{Host: cfg.SMTPHost, User: cfg.SMTPUser, Password: cfg.SMTPPassword, From: cfg.MailFrom, Plain: cfg.SMTPPlain})
	if err != nil {
		return nil, err
	}
	s.Mailer = sender
	return s, nil
}

// Service is all of it, put together.
type Service struct {
	// Handler serves the API, the probes and the web app.
	http.Handler
	news *news
}

// Work does what nobody asks for, such as sending mails, until ctx ends. Then it
// returns after what is under way, 20 seconds later at most.
func (s Service) Work(ctx context.Context) { s.news.work(ctx) }

// New puts the service together. app may be nil. When stopping ends, the streams that
// stay open as long as a page does end too, so that the service need not wait for them.
func New(stopping context.Context, cfg config.Config, db *pgxpool.Pool, app fs.FS) (*Service, error) {
	people := Accounts(db)
	people.Options = account.Options{Registration: cfg.Registration, Guests: cfg.Guests, URL: cfg.PublicURL, IdpName: cfg.IdpLabel}
	house := paper.House{Name: "KataLab", Origin: cfg.PublicURL}
	mails, err := mails(cfg, db, house)
	if err != nil {
		return nil, err
	}
	if mails.Mailer != nil {
		people.Mailer = letters{mails, house}
	}
	notifications := &notification.Service{Store: notificationpg.NewStore(db), Now: now, NewID: uuid.NewV7}
	news := &news{accounts: people, notifications: notifications, mails: mails, house: house, wake: make(chan struct{}, 1)}
	people.News = news
	if cfg.GoogleID != "" {
		issuer := cfg.GoogleIssuer
		if issuer == "" {
			issuer = google.Issuer
		}
		people.Google = google.New(issuer, cfg.GoogleID, cfg.GoogleSecret, cfg.PublicURL+"/auth/google/callback")
	}
	idp, err := connectIdp(stopping, cfg, db, people)
	if err != nil {
		return nil, err
	}
	imprint, privacy, err := site.Legal(cfg.LegalDir)
	if err != nil {
		return nil, err
	}
	hub := live.New(live.MaxWatchers)
	context.AfterFunc(stopping, hub.Close)
	courses := &course.Service{Store: coursepg.NewStore(db), Catalogue: coursecatalogue.Embedded(), Now: now, Announcer: announcer{hub}}
	var runners []run.Runner
	for _, url := range cfg.Runners {
		runners = append(runners, runrpc.NewRunner(url, cfg.RunnerToken))
	}
	practise := &practice.Service{Store: practicepg.NewStore(db), Catalogue: practicecatalogue.Embedded(), Progress: progress{courses}, Now: now}
	// A lesson or design task done counts on the map like a passed run.
	courses.Completed = func(ctx context.Context, actor kernel.Actor, id string) {
		if err := practise.Ran(ctx, actor, id, true); err != nil {
			slog.Error("noting a completion for the concept map", "err", err)
		}
	}
	checks := run.New(catalogue.Embedded(), recorder{courses, practise}, runners, now)
	courses.Languages = checks.Languages
	checks.Harness = harness.Writer{}
	// The marker of a harness's lines: random, not from the clock.
	checks.Nonce = func() string { return strings.ReplaceAll(uuid.New().String(), "-", "") }
	ask, err := tutors(cfg, db, courses.Catalogue, checks)
	if err != nil {
		return nil, err
	}
	ask.Coach, ask.News = practise.Coach, news
	// A review that covers every must-have completes a design task; where the
	// tutor cannot review, the learner's own tick does (spec 010).
	ask.Reviewed = func(ctx context.Context, actor kernel.Actor, exercise string) error {
		if err := practise.Ran(ctx, actor, exercise, true); err != nil {
			slog.Error("noting a review for the concept map", "err", err)
		}
		return courses.Solved(ctx, actor, exercise)
	}
	courses.CanReview = ask.CanReview
	ask.Counted = func(ctx context.Context, actor kernel.Actor, exercise string) {
		if exercise == tutor.ForYou {
			return
		}
		if err := practise.Asked(ctx, actor, exercise); err != nil {
			slog.Error("noting a question for the concept map", "err", err)
		}
	}
	inbox := reports(stopping, cfg, db, news)
	about := site.Handler{Tutor: ask.Available, Idp: people.Offers, Site: &pb.GetSiteResponse{
		Guests: cfg.Guests, Registration: cfg.Registration, Google: people.Google != nil, Mail: people.Mailer != nil,
		Imprint: imprint, Privacy: privacy, Reports: inbox.Inbox != nil,
	}}
	accounts := accountrpc.Handler{Service: people, CookieSecure: cfg.CookieSecure, TrustProxy: cfg.TrustProxy}
	runs := runrpc.Handler{TrustProxy: cfg.TrustProxy, Service: checks}

	rpc := connect.NewServer(rpcx.MapErrors, accounts.Authorize)
	katalabv1connect.RegisterSiteServiceHandler(rpc, about)
	katalabv1connect.RegisterAccountServiceHandler(rpc, accounts)
	katalabv1connect.RegisterCourseServiceHandler(rpc, courserpc.Handler{Service: courses})
	katalabv1connect.RegisterRunServiceHandler(rpc, runs)
	katalabv1connect.RegisterLiveServiceHandler(rpc, liverpc.Handler{Hub: hub})
	katalabv1connect.RegisterPracticeServiceHandler(rpc, practicerpc.Handler{Service: practise})

	katalabv1connect.RegisterTutorServiceHandler(rpc, tutorrpc.Handler{Service: ask, TrustProxy: cfg.TrustProxy})
	katalabv1connect.RegisterTutorAdminServiceHandler(rpc, tutorrpc.Admin{Service: ask})

	katalabv1connect.RegisterReportServiceHandler(rpc, reportrpc.Handler{Service: inbox, TrustProxy: cfg.TrustProxy})

	katalabv1connect.RegisterMailServiceHandler(rpc, mailrpc.Handler{Service: mails})
	katalabv1connect.RegisterNotificationServiceHandler(rpc, notificationrpc.Handler{Service: notifications, Offer: news.offer()})
	if idp != nil {
		channel.Keep(stopping, idp, channel.Program{Notifications: notificationidp.Settings{
			Service: notifications, Offer: news.offer(), Who: people.AskedFor, Page: "/account/notifications",
		}}, nil)
	}

	mux := http.NewServeMux()
	connecthttp.Mount(mux, rpc, connecthttp.WithReadMaxBytes(1<<20))
	accounts.GoogleRoutes(mux)
	accounts.IdpRoutes(mux)
	mux.HandleFunc("GET /healthz", func(w http.ResponseWriter, _ *http.Request) { _, _ = w.Write([]byte("ok")) })
	mux.HandleFunc("GET /readyz", func(w http.ResponseWriter, r *http.Request) {
		ctx, cancel := context.WithTimeout(r.Context(), time.Second)
		defer cancel()
		if err := db.Ping(ctx); err != nil {
			http.Error(w, "database unavailable", http.StatusServiceUnavailable)
			return
		}
		_, _ = w.Write([]byte("ok"))
	})
	if app != nil {
		mux.Handle("/", webui.Handler(app))
	}
	// A page of another site cannot use the session cookie.
	return &Service{Handler: headers(http.NewCrossOriginProtection().Handler(mux)), news: news}, nil
}

// connectIdp wires the operator's identity provider: a client that is configured by
// hand, or idp by one line, which an admin can also paste later. It returns the latter.
func connectIdp(stopping context.Context, cfg config.Config, db *pgxpool.Pool, people *account.Service) (*idpkit.Idp, error) {
	switch {
	case cfg.IdpIssuer != "":
		people.LineFrom = account.FromSettings
		people.Idp = idp.New(cfg.IdpIssuer, cfg.IdpID, cfg.IdpSecret, cfg.PublicURL+"/auth/idp/callback")
		return nil, nil
	case cfg.IdpLine == "" && (cfg.SecretKey == "" || line.Usable(cfg.PublicURL) != nil):
		return nil, nil // nobody asked for idp, so the service runs without
	}
	people.LineFrom = account.FromPage
	if cfg.IdpLine != "" {
		people.LineFrom = account.FromEnvironment
	}
	sealed, err := box.New(cfg.SecretKey)
	if err != nil {
		return nil, err
	}
	connected := make(chan struct{})
	defer close(connected)
	there, err := line.Open(stopping,
		line.Settings{Text: cfg.IdpLine, PublicURL: cfg.PublicURL, Version: cfg.Version, Label: cfg.IdpLabel},
		line.Stores{Connection: accountpg.NewStateStore(db, sealed, "connection"), Watch: accountpg.NewStateStore(db, sealed, "watch")},
		account.Roster{Store: people.Store},
		func(ctx context.Context, who account.Subject) error {
			<-connected // people has its Line
			return people.Gone(ctx, who)
		})
	if err != nil {
		return nil, fmt.Errorf("the connection with idp, which KATALAB_SECRET_KEY seals: %w", err)
	}
	people.Line = there
	return there.Idp(), nil
}

// announcer passes the changes of course on to the pages of the account.
type announcer struct{ hub *live.Hub }

func (a announcer) Changed(actor kernel.Actor, w *course.Work) {
	d := w.Data()
	a.hub.Publish(actor.ID, live.Event{Work: &live.Work{
		Exercise: d.ExerciseID, Source: d.Source, Version: d.Version, State: string(w.State()), ChangedAt: d.ChangedAt,
	}})
}

// recorder passes a finished run on: a success to course, every run of a
// member to the concept map. The map is not worth failing a run for.
type recorder struct {
	courses  *course.Service
	practise *practice.Service
}

func (r recorder) Ran(ctx context.Context, actor kernel.Actor, exercise string, solved bool, reviewFor string) error {
	// A review runs on a copy: it counts for the map and solves nothing
	// (FR-011). Guests have no reviews.
	if reviewFor != "" && !actor.Guest {
		if err := r.practise.Reviewed(ctx, actor, exercise, reviewFor, solved); err != nil {
			slog.Error("noting a review for the concept map", "err", err)
		}
		return nil
	}
	if err := r.practise.Ran(ctx, actor, exercise, solved); err != nil {
		slog.Error("noting a run for the concept map", "err", err)
	}
	if !solved {
		return nil
	}
	return r.courses.Solved(ctx, actor, exercise)
}

// progress tells the concept map what an account has solved.
type progress struct{ courses *course.Service }

func (p progress) Solved(ctx context.Context, actor kernel.Actor) (map[string]time.Time, error) {
	works, err := p.courses.Store.List(ctx, actor)
	solved := map[string]time.Time{}
	for id, w := range works {
		if !w.SolvedAt.IsZero() {
			solved[id] = w.SolvedAt
		}
	}
	return solved, err
}

// exercises are the courses as the tutor knows them: without solutions.
type exercises struct{ course.Catalogue }

func (c exercises) Exercise(id string) (tutor.Exercise, bool) {
	e, ok := c.Catalogue.Exercise(id)
	out := tutor.Exercise{
		ID: e.ID, Name: e.Name, Language: e.Language, Description: e.Description, Hint: e.Hint, Intro: e.Intro, Source: e.Source,
	}
	if t := e.Task; t != nil {
		d := &tutor.Design{Product: t.Product, MaxBoxes: t.MaxBoxes, MaxArrows: t.MaxArrows}
		var req strings.Builder
		for _, r := range t.Functional {
			fmt.Fprintf(&req, "- functional: %s\n", r)
		}
		for _, r := range t.NonFunctional {
			fmt.Fprintf(&req, "- non-functional: %s\n", r)
		}
		d.Requirements = req.String()
		for _, s := range t.Steps {
			d.Steps = append(d.Steps, tutor.Step{ID: s.ID, Title: s.Title})
		}
		for _, p := range t.Rubric {
			d.Rubric = append(d.Rubric, tutor.Point{ID: p.ID, Text: p.Text, Must: p.Must, Lesson: p.Lesson})
		}
		out.Design = d
	}
	return out, ok
}

// tutors wires the tutor. Without a secret key it offers nothing.
func tutors(cfg config.Config, db *pgxpool.Pool, courses course.Catalogue, checks tutor.Checker) (*tutor.Service, error) {
	s := &tutor.Service{
		Store: tutorpg.NewStore(db), Catalogue: exercises{courses}, Models: provider.New(), Checker: checks, Allowed: cfg.TutorURLs, Now: now, NewID: uuid.NewV7,
	}
	if cfg.SecretKey != "" {
		sealer, err := box.New(cfg.SecretKey)
		if err != nil {
			return nil, err
		}
		s.Sealer = sealer
	}
	return s, nil
}

// answersEvery is how often postgate is asked for answers to reports.
const answersEvery = 20 * time.Second

// reports wires the bug reports. Without postgate nobody can send any.
func reports(stopping context.Context, cfg config.Config, db *pgxpool.Pool, news *news) *report.Service {
	s := &report.Service{Store: reportpg.NewStore(db), News: news, Now: now}
	if cfg.PostgateURL == "" {
		return s
	}
	s.Inbox = postgate.New(cfg.PostgateURL, cfg.PostgateKey, cfg.Version)
	go func() {
		tick := time.NewTicker(answersEvery)
		defer tick.Stop()
		for {
			if err := s.Deliver(stopping); err != nil && stopping.Err() == nil {
				slog.Warn("reading the answers to reports", "err", err)
			}
			select {
			case <-stopping.Done():
				return
			case <-tick.C:
			}
		}
	}()
	return s
}

// headers every answer carries.
func headers(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		h := w.Header()
		h.Set("X-Content-Type-Options", "nosniff")
		h.Set("X-Frame-Options", "DENY")
		h.Set("Referrer-Policy", "same-origin")
		next.ServeHTTP(w, r)
	})
}

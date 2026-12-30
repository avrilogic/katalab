package server

import (
	"context"
	"errors"
	"fmt"
	"log/slog"
	"time"
	"uuid"

	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/mail"
	"katalab/internal/notification"
	"katalab/internal/platform/paper"
	"katalab/internal/report"
)

// worthSending is how long a mail with news is tried.
const worthSending = 3 * 24 * time.Hour

// news tells people what happened, in the app and by mail, as they chose
// (docu/notifications.md). The modules say what happened; here are the words, and
// here meet those who know the list, the addresses and the mails.
type news struct {
	accounts      *account.Service
	notifications *notification.Service
	mails         *mail.Service
	house         paper.House
	// wake has a place for one: there is a mail to send.
	wake chan struct{}
}

// words are news for one person.
type words struct {
	notification.News
	// button leads to the page that it is about.
	button string
	// notYou is what to do if it was somebody else, or empty.
	notYou string
	// quote is what somebody wrote; it stands below lead then, instead of the text.
	lead, quote string
	// told: a mail said it already.
	told bool
}

func (w words) paper() paper.Paper {
	p := paper.Paper{Subject: w.Title, Blocks: []paper.Block{paper.Text(w.Text)}}
	if w.quote != "" {
		p.Blocks = []paper.Block{paper.Text(w.lead), paper.Quote(w.quote)}
	}
	p.Blocks = append(p.Blocks, paper.Button{Label: w.button, To: w.Target})
	if w.notYou != "" {
		p.Blocks = append(p.Blocks, paper.Warn{Lead: "Was it not you?", Text: w.notYou})
	}
	if p.Choose = len(w.Kind.Mails()) > 1; !p.Choose {
		p.Foot = "This mail always comes, because it guards your account."
	}
	return p
}

// Tell implements account.News.
func (n *news) Tell(ctx context.Context, h account.Happened) {
	var err error
	// It ends every session, also that of who got in.
	notYou := "Go to the sign-in page and choose \"Forgot password\": a new one signs out everybody else."
	own := func(title, text string) {
		err = n.tell(ctx, h.Account, words{
			News:   notification.News{Kind: notification.Account, Title: title, Text: text, Target: "/account"},
			button: "Open your account",
			notYou: notYou,
			told:   h.Told,
		})
	}
	switch h.What {
	case account.PasswordChanged:
		own("Your password was changed", "Your account has a new password, and all other browsers are signed out.")
	case account.PasswordSet:
		own("Your account has a password now", "Your account can be opened with a password from now on.")
	case account.Connected:
		notYou = "Disconnect it on the page of your account, and choose a new password there."
		own(h.Provider+" opens your account", "An account of "+h.Provider+" was connected with yours and can sign in to it.")
	case account.Disconnected:
		own(h.Provider+" was disconnected", "Your account of "+h.Provider+" does not open this one any more.")
	case account.Held:
		err = n.admins(ctx, words{
			News: notification.News{
				Kind: notification.Leaving, Title: "Accounts wait for your yes", Target: "/admin/accounts",
				Text: "Within a day, more accounts than usual were deleted at " + h.Provider + ". The further ones stay here until you have looked at the list and say that they go.",
			},
			button: "Look at the accounts",
		})
	case account.Opened:
		err = n.admins(ctx, words{
			News: notification.News{
				Kind: notification.People, Title: "Somebody made an account", Target: "/admin/accounts",
				// Without a name: this outlives an account that is deleted.
				Text: "They can practise with an account of their own now. The list of accounts says who.",
			},
			button: "Look at the accounts",
		})
	}
	if err != nil {
		slog.Error("news did not get everywhere", "error", err)
	}
}

// Answered implements report.News.
func (n *news) Answered(ctx context.Context, id uuid.UUID, u report.Update) error {
	to, err := n.accounts.Reach(ctx, id)
	if kernel.Is(err, kernel.NotFound) {
		return nil
	}
	if err != nil {
		return err
	}
	return n.tell(ctx, to, words{
		News: notification.News{
			Kind: notification.Answers, Title: fmt.Sprintf("Your report #%d was answered", u.Number), Text: u.Text,
			Target: "/notifications", Event: fmt.Sprintf("answer %d", u.Cursor),
		},
		lead:   "There is an answer to what you reported. If something is still wrong, report it again and name the number.",
		quote:  u.Text,
		button: "See it in KataLab",
	})
}

// BudgetLow implements tutor.News.
func (n *news) BudgetLow(ctx context.Context) {
	err := n.admins(ctx, words{
		News: notification.News{
			Kind: notification.Budget, Title: "The tutor has used 80 % of its budget", Target: "/admin/tutor",
			Text: "When the budget of this month is used up, the tutor stops until the 1st. You can change the budget, or switch the tutor off.",
		},
		button: "Open usage and limits",
	})
	if err != nil {
		slog.Error("not every admin hears of the budget", "error", err)
	}
}

// offer is what people see when they choose, here and at idp. What is not for admins is
// for the one whom it is about.
func (n *news) offer() notification.Offer {
	return notification.Offer{
		Kinds: map[notification.Kind]notification.Label{
			notification.Answers: {Name: "Answers", Text: "To problems, ideas and questions that you reported"},
			notification.Budget:  {Name: "Budget of the tutor", Text: "Of what a month has, 80 % are used", Admins: true},
			notification.People:  {Name: "New accounts", Text: "Somebody made one here themselves", Admins: true},
			notification.Leaving: {Name: "Accounts that wait to go", Text: "Many were deleted at the identity service, and the rest needs your yes", Admins: true},
		},
		Always: []string{
			"Your password is changed, or your account gets one",
			"Google or another service opens your account from now on, or does not any more",
		},
		WithoutMail: n.mails.Mailer == nil,
	}
}

func (n *news) admins(ctx context.Context, w words) error {
	who, err := n.accounts.Administrators(ctx)
	for _, a := range who {
		err = errors.Join(err, n.tell(ctx, a, w))
	}
	return err
}

func (n *news) tell(ctx context.Context, to account.Account, w words) error {
	ctx = context.WithoutCancel(ctx) // it happened, whether somebody waits for the answer or not
	byMail, err := n.notifications.Tell(ctx, to.ID, w.News)
	if byMail && !w.told {
		event := ""
		if w.Event != "" {
			event = w.Event + " " + to.ID.String()
		}
		err = errors.Join(err, n.post(ctx, to, w.paper(), event))
	}
	return err
}

func (n *news) post(ctx context.Context, to account.Account, p paper.Paper, event string) error {
	err := n.mails.Post(ctx, mail.Mail{To: to.Email, Account: to.ID, Letter: mail.Letter(p.Letter(n.house))}, worthSending, event)
	select {
	case n.wake <- struct{}{}:
	default: // it is awake already
	}
	return err
}

// work sends what waits, and in the morning the mails of the day, until ctx ends.
// Each process of the service does it; which one sends, the database says.
func (n *news) work(ctx context.Context) {
	minute, hour := time.NewTicker(time.Minute), time.NewTicker(time.Hour)
	defer minute.Stop()
	defer hour.Stop()
	n.tidy(ctx)
	for {
		n.day(ctx)
		failed, err := n.mails.Deliver(ctx)
		for _, why := range failed {
			slog.Warn("a mail did not go out", "why", why)
		}
		trouble(ctx, "sending mails", err)
		select {
		case <-ctx.Done():
			return
		case <-n.wake:
		case <-minute.C:
		case <-hour.C:
			n.tidy(ctx)
		}
	}
}

func (n *news) tidy(ctx context.Context) {
	trouble(ctx, "tidying up", errors.Join(n.notifications.Tidy(ctx), n.mails.Tidy(ctx)))
}

// day writes the mails of the day that are due.
func (n *news) day(ctx context.Context) {
	due, err := n.notifications.Due(ctx)
	trouble(ctx, "the mails of the day", err)
	for _, m := range due {
		trouble(ctx, "a mail of the day", n.sum(ctx, m))
	}
}

func (n *news) sum(ctx context.Context, m notification.Summary) error {
	if len(m.Entries) > 0 {
		to, err := n.accounts.Reach(ctx, m.Account)
		if kernel.Is(err, kernel.NotFound) {
			return nil // and what there was to tell is gone with them
		}
		if err != nil {
			return err
		}
		// Every process writes it, and one of them counts.
		if err := n.post(ctx, to, ofTheDay(m), dayEvent(m.Account, m.Until)); err != nil {
			return err
		}
	}
	return n.notifications.Told(ctx, m)
}

func dayEvent(account uuid.UUID, until time.Time) string {
	return "day " + account.String() + " " + until.UTC().Format(time.RFC3339)
}

func ofTheDay(m notification.Summary) paper.Paper {
	var things paper.Things
	for _, e := range m.Entries {
		things = append(things, paper.Thing{Title: e.Title, Text: e.Text, At: e.At.UTC().Format("2 January 2006, 15:04 UTC"), To: e.Target})
	}
	subject := m.Entries[0].Title
	if more := len(m.Entries) - 1; more > 0 {
		subject = fmt.Sprintf("%s, and %d more", subject, more)
	}
	return paper.Paper{
		Subject: subject, Title: "What happened since yesterday", Choose: true,
		Blocks: []paper.Block{things, paper.Button{Label: "Open the list", To: "/notifications"}},
		Foot:   "You get one mail a day with what can wait.",
	}
}

func trouble(ctx context.Context, what string, err error) {
	if err != nil && ctx.Err() == nil {
		slog.Error("in the background: "+what, "error", err)
	}
}

// testLetter is what the test mail says.
func testLetter(h paper.House) mail.Letter {
	return mail.Letter(paper.Paper{
		Subject: "Test mail from " + h.Name,
		Title:   "Mail works",
		Blocks: []paper.Block{
			paper.Text("Somebody pressed \"Send a test mail\" in the administration. The mail server has taken this mail, so all others go out as well."),
			paper.Quiet("There is nothing to do."),
		},
	}.Letter(h))
}

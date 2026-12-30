package server

import (
	"context"
	"strings"
	"testing"
	"time"
	"uuid"

	"katalab/internal/account"
	"katalab/internal/kernel"
	"katalab/internal/mail"
	mailpg "katalab/internal/mail/pg"
	"katalab/internal/notification"
	notificationpg "katalab/internal/notification/pg"
	"katalab/internal/platform/paper"
	"katalab/internal/platform/testdb"
	"katalab/internal/report"
)

// Whoever is deleted stands nowhere any more, whether idp says so or they do it
// themselves. The test asks for a row of hers in each table that knows accounts, so a new
// one needs a line below.
func TestNothingIsLeft(t *testing.T) {
	theirs := []string{
		`INSERT INTO works SELECT id, 'dsa/x', 'code of ' || name, 1, now() FROM accounts WHERE id = $1`,
		`WITH p AS (INSERT INTO tutor_providers VALUES (gen_random_uuid(), 'P', 'openai', '', '', true) RETURNING id)
			INSERT INTO tutor_agreements SELECT $1, id, now() FROM p`,
		`INSERT INTO tutor_blocked VALUES ($1)`,
		`INSERT INTO tutor_messages SELECT gen_random_uuid(), id, 'dsa/x', 'I am ' || name, false, false, false, now() FROM accounts WHERE id = $1`,
		`INSERT INTO tutor_usage VALUES (gen_random_uuid(), $1, 'question', 'm', 7, false, now())`,
		`INSERT INTO practice_actions VALUES ($1, now(), 'dsa/x', 'hint')`,
		`INSERT INTO practice_profiles VALUES ($1, '{}', 20, 'go', true, 1)`,
		`INSERT INTO practice_days SELECT id, now(), '[]', 1, 'A list for ' || name, 1 FROM accounts WHERE id = $1`,
		`INSERT INTO notification_ways VALUES ($1, 'quiet', '{}')`,
		`INSERT INTO idp_ways VALUES ('move', 'move', $1, NULL, '/', '{}', NULL, now() + interval '1 hour')`,
	}
	ways := map[string]func(*account.Service, account.Account) error{
		"gone at idp": func(s *account.Service, a account.Account) error { return s.Gone(t.Context(), a.Idp) },
		"by themselves": func(s *account.Service, a account.Account) error {
			c, err := s.Authenticate(t.Context(), "token")
			if err != nil {
				return err
			}
			return s.Delete(t.Context(), c, a.Email, "")
		},
	}
	for way, leave := range ways {
		t.Run(way, func(t *testing.T) {
			ctx, db, out := t.Context(), testdb.New(t), &postbox{}
			people := Accounts(db)
			n := &news{
				accounts:      people,
				notifications: &notification.Service{Store: notificationpg.NewStore(db), Now: now, NewID: uuid.NewV7},
				mails:         &mail.Service{Store: mailpg.NewStore(db), Mailer: out, Now: now, NewID: uuid.NewV7},
				house:         paper.House{Name: "KataLab", Origin: "https://katalab.example.org"},
				wake:          make(chan struct{}, 1),
			}
			people.News = n
			must := func(err error) {
				t.Helper()
				if err != nil {
					t.Fatal(err)
				}
			}
			there := account.Subject{Issuer: "https://id.example.org", Sub: "sub-qvx"}
			ada := account.Account{
				ID: uuid.NewV7(), Email: "zyx.quorra@example.org", Name: "Zyx Quorra", GoogleSub: "google-qvx", Idp: there, KeptBy: there.Issuer, CreatedAt: now(),
			}
			hash := people.Secrets.HashToken
			must(people.Store.Join(ctx, ada, account.Session{TokenHash: hash("token"), AccountID: ada.ID, CreatedAt: now(), ExpiresAt: now().Add(time.Hour)}))
			for _, sql := range theirs {
				_, err := db.Exec(ctx, sql, ada.ID)
				must(err)
			}
			// One mail is sent, and one waits.
			must(n.Answered(ctx, ada.ID, report.Update{Cursor: 1, Number: 1, Text: "Dear " + ada.Name}))
			_, err := n.mails.Deliver(ctx)
			must(err)
			must(n.Answered(ctx, ada.ID, report.Update{Cursor: 2, Number: 2, Text: "Dear " + ada.Name}))
			later := now().Add(time.Hour)
			for token, l := range map[string]account.Link{
				"register": {Purpose: account.Registering, Email: ada.Email, Name: ada.Name},
				// From before she had another address.
				"undo": {Purpose: account.UndoingGoogle, Email: "old." + ada.Email, Account: ada.ID, GoogleSub: ada.GoogleSub},
			} {
				l.TokenHash, l.ExpiresAt = hash(token), later
				must(people.Store.PutLink(ctx, l, now()))
			}
			// Another browser, in which she was asked and never answered.
			must(people.Store.KeepWay(ctx, account.Way{
				TokenHash: hash("way"), Wish: account.WishSignIn, Trip: []byte(`{}`), ExpiresAt: later,
				Person: &account.Person{Subject: there, Email: ada.Email, Name: ada.Name},
			}, now()))
			// Somebody else keeps what is theirs, the mail as well.
			bob, _, err := people.Create(ctx, "bob@example.org", "Bob", true, "")
			must(err)
			must(n.Answered(ctx, bob.ID, report.Update{Cursor: 3, Number: 3, Text: "Dear Bob"}))

			// tables says which of them have a row that says one of these words.
			tables := func(words ...string) map[string]int {
				t.Helper()
				rows, err := db.Query(ctx, `SELECT table_name::text FROM information_schema.tables WHERE table_schema = current_schema()`)
				must(err)
				var names []string
				for rows.Next() {
					var name string
					must(rows.Scan(&name))
					names = append(names, name)
				}
				must(rows.Err())
				found := map[string]int{}
				for _, name := range names {
					var count int
					must(db.QueryRow(ctx, `SELECT count(*) FROM `+name+` r WHERE r::text ILIKE ANY ($1)`, words).Scan(&count))
					if count > 0 {
						found[name] = count
					}
				}
				return found
			}
			hers := []string{"%quorra%", "%qvx%", "%" + ada.ID.String() + "%"}

			before := tables(hers...)
			var knows []string
			must(db.QueryRow(ctx, `SELECT coalesce(array_agg(conrelid::regclass::text), '{}') FROM pg_constraint
				WHERE confrelid = 'accounts'::regclass AND contype = 'f'`).Scan(&knows))
			for _, name := range knows {
				if before[name] == 0 {
					t.Errorf("%s knows accounts, and she has left nothing there", name)
				}
			}
			if len(knows) < 10 || before["accounts"] != 1 || before["mail_links"] != 2 || before["mails"] != 2 || before["idp_ways"] != 2 {
				t.Fatalf("the test looks in the wrong place: %v, she is in %v", knows, before)
			}

			must(leave(people, ada))
			if left := tables(hers...); len(left) > 0 {
				t.Errorf("she is still in %v", left)
			}
			var cost int64
			must(db.QueryRow(ctx, `SELECT sum(cost) FROM tutor_usage WHERE account_id IS NULL`).Scan(&cost))
			if cost != 7 {
				t.Errorf("what her questions have cost: %d", cost)
			}

			// Once more, and what was under way meanwhile.
			must(people.Gone(ctx, there))
			must(people.Store.CallAs(ctx, ada))
			must(n.Answered(ctx, ada.ID, report.Update{Cursor: 4, Number: 4, Text: "Dear " + ada.Name}))
			must(n.post(context.WithoutCancel(ctx), ada, paper.Paper{Subject: "Dear " + ada.Name}, "late "+ada.ID.String()))
			if left := tables(hers...); len(left) > 0 {
				t.Errorf("she came back in %v", left)
			}
			out.sent = nil
			_, err = n.mails.Deliver(ctx)
			must(err)
			if got := out.subjects(); len(got) != 1 || !strings.HasPrefix(got[0], bob.Email) {
				t.Errorf("mails that went out: %q", got)
			}
		})
	}
}

// Whoever waits and has only idp as a way in can still choose a password by mail. From
// then on the account is theirs, whatever an admin says yes to.
func TestAPasswordKeepsWhatWaits(t *testing.T) {
	ctx, db := t.Context(), testdb.New(t)
	people := Accounts(db)
	admin := kernel.Actor{ID: uuid.NewV7(), Admin: true}
	for _, first := range []string{"idp says it again", "an admin says yes"} {
		there := account.Subject{Issuer: "https://id.example.org", Sub: first}
		ada := account.Account{ID: uuid.NewV7(), Email: "ada" + first[:3] + "@example.org", Name: "Ada", Idp: there, CreatedAt: now(), HeldAt: now()}
		if err := people.Store.Insert(ctx, ada); err != nil {
			t.Fatal(err)
		}
		if err := people.Store.Hold(ctx, ada.ID, now()); err != nil {
			t.Fatal(err)
		}
		if _, err := people.Store.SetPassword(ctx, ada.ID, "hash", []byte{}); err != nil {
			t.Fatal(err)
		}
		if first == "idp says it again" {
			if err := people.Gone(ctx, there); err != nil {
				t.Errorf("%s: %v", first, err)
			}
		}
		if err := people.LetGo(ctx, admin, []uuid.UUID{ada.ID}); err != nil {
			t.Errorf("%s: %v", first, err)
		}
		a, err := people.Store.ByID(ctx, ada.ID)
		if err != nil || !a.HeldAt.IsZero() || a.Idp != (account.Subject{}) || a.PasswordHash != "hash" {
			t.Errorf("%s: %+v %v", first, a, err)
		}
	}
}

// Somebody has to be left who looks after KataLab, whatever idp says.
func TestTheLastAdminStays(t *testing.T) {
	ctx, people := t.Context(), Accounts(testdb.New(t))
	there := account.Subject{Issuer: "https://id.example.org", Sub: "ada"}
	ada := account.Account{ID: uuid.NewV7(), Email: "ada@example.org", Name: "Ada", Idp: there, KeptBy: there.Issuer, Admin: true, CreatedAt: now()}
	if err := people.Store.Insert(ctx, ada); err != nil {
		t.Fatal(err)
	}
	if err := people.Gone(ctx, there); !kernel.Is(err, kernel.Precondition) {
		t.Errorf("the only one: %v", err)
	}
	if _, _, err := people.Create(ctx, "bob@example.org", "Bob", true, ""); err != nil {
		t.Fatal(err)
	}
	if err := people.Gone(ctx, there); err != nil {
		t.Errorf("told again, with another one: %v", err)
	}
	if _, err := people.Store.ByID(ctx, ada.ID); !kernel.Is(err, kernel.NotFound) {
		t.Errorf("she is still there: %v", err)
	}
}

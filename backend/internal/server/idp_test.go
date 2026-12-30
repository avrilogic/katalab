package server_test

import (
	"bufio"
	"bytes"
	"context"
	"encoding/binary"
	"encoding/json"
	"io"
	"net"
	"net/http"
	"net/http/cookiejar"
	"net/http/httptest"
	"net/url"
	"slices"
	"strings"
	"testing"
	"time"

	"code.jeanavril.com/jean/idp-kit/go/oidctest"
	"code.jeanavril.com/jean/idp-kit/go/watch"
	"github.com/jackc/pgx/v5/pgxpool"

	"katalab/internal/account"
	"katalab/internal/platform/box"
	"katalab/internal/platform/config"
	"katalab/internal/platform/testdb"
	"katalab/internal/server"
)

// Accounts that idp keeps (spec 015), over HTTP against the test idp of idp-kit.

const (
	secretKey = "a secret key for tests, long enough"
	password  = "correct horse battery"
	// comparePath is where the test idp hears of sessions and accounts.
	comparePath = "/events/compare"
)

// installation is KataLab with a database of its own and an idp beside it.
type installation struct {
	t   *testing.T
	url string
	db  *pgxpool.Pool
	idp *oidctest.Provider
	cfg config.Config
	// down: idp says nothing.
	down bool
	// stop ends the service, as a new version does.
	stop func()
}

func install(t *testing.T, change func(*config.Config, *oidctest.Provider)) *installation {
	t.Helper()
	i := &installation{t: t, db: testdb.New(t), idp: oidctest.New()}
	t.Cleanup(i.idp.Close)
	i.cfg = config.Config{Registration: true, Guests: true, SecretKey: secretKey, IdpLine: i.idp.Line()}
	if change != nil {
		change(&i.cfg, i.idp)
	}
	i.start()
	t.Cleanup(func() { i.stop() })
	return i
}

func (i *installation) start() {
	i.t.Helper()
	var h http.Handler
	web := httptest.NewUnstartedServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { h.ServeHTTP(w, r) }))
	if at, again := strings.CutPrefix(i.url, "http://"); again {
		// A new version runs where the old one did; idp would take another for a copy.
		_ = web.Listener.Close()
		eventually(i.t, "the port is free again", func() bool {
			l, err := net.Listen("tcp", at)
			web.Listener = l
			return err == nil
		})
	}
	web.Start()
	i.url, i.cfg.PublicURL = web.URL, web.URL
	ctx, cancel := context.WithCancel(context.Background())
	compared := i.idp.Asked(comparePath)
	var err error
	if h, err = server.New(ctx, i.cfg, i.db, nil); err != nil {
		i.t.Fatal(err)
	}
	i.stop = func() {
		cancel()
		web.CloseClientConnections()
		web.Close()
	}
	if i.cfg.IdpLine != "" {
		eventually(i.t, "connected", func() bool {
			return i.browser().must("SiteService/GetSite", nil).text("idpAddress") == i.idp.URL
		})
		eventually(i.t, "compared", func() bool { return i.idp.Asked(comparePath) > compared || i.down })
	}
}

// eventually waits until met. What idp says has to count within two seconds; the rest
// is for a machine that is busy.
func eventually(t *testing.T, what string, met func() bool) time.Duration {
	t.Helper()
	began := time.Now()
	for !met() {
		if time.Since(began) > 10*time.Second {
			t.Fatalf("%s: not within ten seconds", what)
		}
		time.Sleep(20 * time.Millisecond)
	}
	return time.Since(began)
}

func soon(t *testing.T, what string, met func() bool) {
	t.Helper()
	if took := eventually(t, what, met); took > 2*time.Second {
		t.Errorf("%s: only after %v", what, took)
	}
}

type said map[string]any

func (s said) at(path string) any {
	var v any = map[string]any(s)
	for name := range strings.SplitSeq(path, ".") {
		m, _ := v.(map[string]any)
		v = m[name]
	}
	return v
}

func (s said) text(path string) string { v, _ := s.at(path).(string); return v }

// browser keeps cookies and follows nothing by itself.
type browser struct {
	i *installation
	*http.Client
}

func (i *installation) browser() *browser {
	jar, _ := cookiejar.New(nil)
	return &browser{i, &http.Client{Jar: jar, Timeout: 20 * time.Second, CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}}
}

// call returns the code of a refusal, or nothing.
func (b *browser) call(method string, message said) (said, string) {
	b.i.t.Helper()
	if message == nil {
		message = said{}
	}
	raw, _ := json.Marshal(message)
	r, _ := http.NewRequest(http.MethodPost, b.i.url+"/katalab.v1."+method, bytes.NewReader(raw))
	r.Header.Set("Content-Type", "application/json")
	r.Header.Set("User-Agent", "a browser")
	res, err := b.Do(r)
	if err != nil {
		b.i.t.Fatalf("%s: %v", method, err)
	}
	defer func() { _ = res.Body.Close() }()
	var answer said
	if err := json.NewDecoder(res.Body).Decode(&answer); err != nil {
		b.i.t.Fatalf("%s: %v", method, err)
	}
	if res.StatusCode == http.StatusOK {
		return answer, ""
	}
	return answer, answer.text("code")
}

func (b *browser) must(method string, message said) said {
	b.i.t.Helper()
	answer, code := b.call(method, message)
	if code != "" {
		b.i.t.Fatalf("%s: %v", method, answer)
	}
	return answer
}

// refused calls and wants this code.
func (b *browser) refused(code, method string, message said) string {
	b.i.t.Helper()
	answer, got := b.call(method, message)
	if got != code {
		b.i.t.Errorf("%s: %q %v, want %s", method, got, answer, code)
	}
	return answer.text("message")
}

func (b *browser) open(path string) string {
	b.i.t.Helper()
	res, err := b.Get(b.i.url + path)
	if err != nil {
		b.i.t.Fatal(err)
	}
	_ = res.Body.Close()
	if res.StatusCode != http.StatusSeeOther {
		b.i.t.Fatalf("%s: %d", path, res.StatusCode)
	}
	return res.Header.Get("Location")
}

// back goes to idp, signs in there as whoever the switches say, and returns where
// KataLab sends the browser.
func (b *browser) back(address string) string {
	b.i.t.Helper()
	return b.open("/auth/idp/callback?" + strings.TrimPrefix(b.i.idp.Visit(address), "?"))
}

func (b *browser) me() said { b.i.t.Helper(); return b.must("AccountService/GetMe", nil) }

// as lets the next ones come to idp as this person.
func (i *installation) as(sub, email, name string) {
	i.idp.Set(oidctest.Switches{Claims: map[string]any{"sub": sub, "email": email, "name": name}})
}

func (i *installation) account(email string, admin bool) string {
	i.t.Helper()
	_, first, err := server.Accounts(i.db).Create(i.t.Context(), email, "Here", admin, "")
	if err != nil {
		i.t.Fatal(err)
	}
	return first
}

// signedIn makes an account that is kept here and signs it in.
func (i *installation) signedIn(email string, admin bool) (*browser, string) {
	i.t.Helper()
	first, b := i.account(email, admin), i.browser()
	b.must("AccountService/SignIn", said{"email": email, "password": first})
	return b, first
}

// opened comes from idp for a new account.
func (i *installation) opened(sub, email string) *browser {
	i.t.Helper()
	i.as(sub, email, "There")
	b := i.browser()
	if to := b.back(b.open("/auth/idp/start?signup=1&next=/account")); to != "/account" {
		i.t.Fatalf("a new account: %s", to)
	}
	i.told(sub)
	return b
}

// told waits until idp has heard who has an account here. Whoever comes back in the
// moment in which the two compare has to sign in again.
func (i *installation) told(sub string) {
	i.t.Helper()
	eventually(i.t, "idp hears of "+sub, func() bool { return slices.Contains(i.idp.Compared().Accounts, sub) })
}

func (i *installation) moved(email, sub string, admin bool) (*browser, string) {
	i.t.Helper()
	b, first := i.signedIn(email, admin)
	i.as(sub, email, "There")
	to := b.must("AccountService/BeginMove", said{"password": first}).text("address")
	if to = b.back(to); to != "/account?done=moved" {
		i.t.Fatalf("moving: %s", to)
	}
	i.told(sub)
	return b, first
}

func TestIdpOpensAccounts(t *testing.T) {
	i := install(t, nil)
	b := i.opened("ada", "Ada@Example.org")
	me := b.me()
	if me.text("account.email") != "ada@example.org" || me.text("account.name") != "There" || me.at("account.hasPassword") == true ||
		"http://"+me.text("account.keptBy") != i.idp.URL {
		t.Errorf("%v", me)
	}

	// Again: the same account, called as idp says now.
	again := i.browser()
	if to := again.back(again.open("/auth/idp/start?next=/dsa")); to != "/dsa" {
		t.Errorf("signing in: %s", to)
	}
	if again.me().text("account.id") != me.text("account.id") {
		t.Errorf("%v", again.me())
	}
	i.idp.Rename("ada", claims("ada@new.example", "Ada B."))
	soon(t, "the new name", func() bool {
		now := b.me()
		return now.text("account.name") == "Ada B." && now.text("account.email") == "ada@new.example"
	})

	// Whoever only wants to sign in is asked first: they may have an account here.
	i.account("bob@example.org", false)
	i.as("bob", "bob@example.org", "Bob")
	b = i.browser()
	if to := b.back(b.open("/auth/idp/start?next=/dsa")); to != "/welcome" {
		t.Fatalf("somebody new: %s", to)
	}
	b.refused("unauthenticated", "AccountService/GetMe", nil)
	if who := b.must("AccountService/GetNewcomer", nil); who.text("email") != "bob@example.org" || who.text("opening") != "OPENING_TAKEN" {
		t.Errorf("%v", who)
	}
	b.refused("already_exists", "AccountService/JoinAsNewcomer", nil)
	b.refused("unauthenticated", "AccountService/LinkNewcomer", said{"email": "bob@example.org", "password": "wrong"})
	// Another browser has nothing to answer.
	i.browser().refused("not_found", "AccountService/JoinAsNewcomer", nil)

	i.as("eve", "eve@example.org", "Eve")
	b = i.browser()
	b.back(b.open("/auth/idp/start"))
	if joined := b.must("AccountService/JoinAsNewcomer", nil); joined.text("account.email") != "eve@example.org" || joined.text("next") != "/" {
		t.Errorf("%v", joined)
	}
	b.refused("not_found", "AccountService/GetNewcomer", nil)
	i.told("eve")

	// An address that idp has not confirmed opens nothing.
	i.idp.Set(oidctest.Switches{Claims: map[string]any{"sub": "x", "email_verified": false}})
	b = i.browser()
	if to := b.back(b.open("/auth/idp/start?signup=1")); to != "/welcome" {
		t.Errorf("unconfirmed: %s", to)
	}
	b.refused("failed_precondition", "AccountService/JoinAsNewcomer", nil)
}

func claims(email, name string) watch.Claims {
	return watch.Claims{Email: email, EmailVerified: true, Name: name}
}

func TestIdpWithoutRegistration(t *testing.T) {
	i := install(t, func(c *config.Config, _ *oidctest.Provider) { c.Registration = false })
	first := i.account("ada@example.org", false)
	i.as("ada", "other@example.org", "Ada")
	b := i.browser()
	if to := b.back(b.open("/auth/idp/start?signup=1&next=/dsa")); to != "/welcome" {
		t.Fatal(to)
	}
	b.refused("failed_precondition", "AccountService/JoinAsNewcomer", nil)
	linked := b.must("AccountService/LinkNewcomer", said{"email": "ada@example.org", "password": first})
	// Connected is not kept: it is still the account of here.
	if linked.text("next") != "/dsa" || linked.text("account.email") != "ada@example.org" || linked.at("account.hasIdp") != true || linked.text("account.keptBy") != "" {
		t.Errorf("%v", linked)
	}
}

// watching opens the stream that every page has, and says what it ended with.
func (b *browser) watching() <-chan string {
	b.i.t.Helper()
	envelope := []byte{0, 0, 0, 0, 2, '{', '}'}
	ctx, cancel := context.WithCancel(b.i.t.Context())
	b.i.t.Cleanup(cancel)
	r, _ := http.NewRequestWithContext(ctx, http.MethodPost, b.i.url+"/katalab.v1.LiveService/Watch", bytes.NewReader(envelope))
	r.Header.Set("Content-Type", "application/connect+json")
	res, err := (&http.Client{Jar: b.Jar}).Do(r)
	if err != nil {
		b.i.t.Fatal(err)
	}
	in, end := bufio.NewReader(res.Body), make(chan string, 1)
	next := func() (last bool, text string) {
		head := make([]byte, 5)
		if _, err := io.ReadFull(in, head); err != nil {
			return true, err.Error()
		}
		body := make([]byte, binary.BigEndian.Uint32(head[1:]))
		if _, err := io.ReadFull(in, body); err != nil {
			return true, err.Error()
		}
		return head[0]&2 != 0, string(body)
	}
	if last, text := next(); last {
		b.i.t.Fatalf("the stream ended at once: %s", text)
	}
	go func() {
		defer func() { _ = res.Body.Close() }()
		for {
			if last, text := next(); last {
				end <- text
				return
			}
		}
	}()
	return end
}

func endsWith(t *testing.T, stream <-chan string, code string) {
	t.Helper()
	select {
	case text := <-stream:
		if !strings.Contains(text, `"`+code+`"`) {
			t.Errorf("the stream ended with %s, want %s", text, code)
		}
	case <-time.After(2 * time.Second):
		t.Errorf("the stream goes on, want %s", code)
	}
}

func TestIdpEndsSessions(t *testing.T) {
	i := install(t, nil)
	b, other := i.opened("ada", "ada@example.org"), i.opened("bob", "bob@example.org")
	live, theirs := b.watching(), other.watching()
	for _, sid := range i.idp.Sessions("ada") {
		i.idp.EndSession(sid)
	}
	endsWith(t, live, "unauthenticated")
	soon(t, "signed out there", func() bool { _, code := b.call("AccountService/GetMe", nil); return code == "unauthenticated" })

	// A password of here, for an account that is connected: it follows the account.
	mine, first := i.signedIn("eve@example.org", false)
	i.as("eve", "eve@there.example", "Eve")
	to := mine.must("AccountService/BeginLink", said{"password": first}).text("address")
	if to = mine.back(to); to != "/account?done=connected" {
		t.Fatalf("connecting: %s", to)
	}
	live = mine.watching()
	i.idp.CloseAccount("eve")
	endsWith(t, live, "permission_denied")
	soon(t, "closed there", func() bool { _, code := mine.call("AccountService/GetMe", nil); return code == "permission_denied" })
	i.browser().refused("permission_denied", "AccountService/SignIn", said{"email": "eve@example.org", "password": first})
	// It can always leave, and comes back when idp opens the account again.
	i.idp.OpenAccount("eve")
	soon(t, "open again", func() bool { _, code := mine.call("AccountService/GetMe", nil); return code == "" })
	if me := mine.me(); me.text("account.email") != "eve@example.org" {
		t.Errorf("an account of here is called as here: %v", me)
	}
	mine.must("AccountService/DisconnectIdp", nil)
	i.idp.RemoveAccount("eve")
	mine.me()

	// Nobody else has noticed anything.
	other.me()
	select {
	case text := <-theirs:
		t.Errorf("somebody else's stream ended: %s", text)
	default:
	}
	i.idp.CloseAccount("bob")
	endsWith(t, theirs, "unauthenticated") // with the account go its sessions there

	// What idp does not announce is no sign-in.
	i.idp.Set(oidctest.Switches{Claims: map[string]any{"sub": "new"}, Events: oidctest.Events{Missing: true}})
	b = i.browser()
	if to := b.back(b.open("/auth/idp/start?signup=1")); to != "/register?problem=idp_unconfirmed" {
		t.Errorf("not announced: %s", to)
	}
}

// Whoever deletes their account at idp for good is deleted here, too, unless the account
// has a way in of its own. More than five a day wait for an admin.
func TestIdpGoneForGood(t *testing.T) {
	i := install(t, nil)
	admin, _ := i.signedIn("admin@example.org", true)
	accounts := func() (all map[string]said) {
		all = map[string]said{}
		list, _ := admin.must("AccountService/ListAccounts", nil)["accounts"].([]any)
		for _, a := range list {
			one := said(a.(map[string]any))
			all[one.text("email")] = one
		}
		return all
	}
	i.opened("ada", "ada@example.org")
	eve, first := i.signedIn("eve@example.org", false)
	i.as("eve", "eve@there.example", "Eve")
	eve.back(eve.must("AccountService/BeginLink", said{"password": first}).text("address"))
	i.told("eve")

	i.idp.RemoveAccount("ada")
	i.idp.RemoveAccount("eve")
	eventually(t, "both are gone", func() bool {
		all := accounts()
		return all["ada@example.org"] == nil && all["eve@example.org"].at("hasIdp") != true
	})
	eve.me()
	i.browser().must("AccountService/SignIn", said{"email": "eve@example.org", "password": first})

	many := []string{"b", "c", "d", "e", "f", "g"}
	for _, sub := range many {
		i.opened(sub, sub+"@example.org")
	}
	for _, sub := range many {
		i.idp.RemoveAccount(sub)
	}
	held := []string{}
	eventually(t, "the last two wait", func() bool {
		all := accounts()
		held = held[:0]
		for _, sub := range many {
			if a := all[sub+"@example.org"]; a.text("heldAt") != "" {
				held = append(held, a.text("id"))
			}
		}
		return len(held) == 2 && len(all) == 4
	})
	told := 0
	list, _ := admin.must("NotificationService/ListNotifications", nil)["entries"].([]any)
	for _, n := range list {
		if said(n.(map[string]any)).text("kind") == "leaving" {
			told++
		}
	}
	if told != 1 {
		t.Errorf("the admin was told %d times: %v", told, list)
	}
	eve.refused("permission_denied", "AccountService/DeleteGoneAccounts", said{"ids": held})
	// What does not wait does not go.
	admin.must("AccountService/DeleteGoneAccounts", said{"ids": append(held, accounts()["eve@example.org"].text("id"))})
	if all := accounts(); len(all) != 2 || all["eve@example.org"] == nil {
		t.Errorf("%v", all)
	}
	eventually(t, "idp hears that they are gone here", func() bool { return len(i.idp.Compared().Accounts) == 0 })
}

func TestIdpTakesWhatIsTyped(t *testing.T) {
	i := install(t, nil)
	i.opened("ada", "ada@example.org")
	first := i.account("bob@example.org", false)
	asked := func() int { return i.idp.Asked("/oauth/challenge") }

	b := i.browser()
	in := b.must("AccountService/SignIn", said{"email": " Ada@example.org ", "password": oidctest.Password})
	if in.text("account.email") != "ada@example.org" {
		t.Errorf("%v", in)
	}
	if q := i.idp.Said("/oauth/challenge"); q.Get("client_ip") != "127.0.0.1" || q.Get("username") != "ada@example.org" {
		t.Errorf("%v", q)
	}
	before := asked()
	words := map[string]bool{}
	for _, c := range []said{
		{"email": "ada@example.org", "password": "wrong"},
		{"email": "nobody@example.org", "password": oidctest.Password},
		{"email": "bob@example.org", "password": oidctest.Password},
	} {
		words[i.browser().refused("unauthenticated", "AccountService/SignIn", c)] = true
	}
	if len(words) != 1 {
		t.Errorf("the words tell who keeps the account: %v", words)
	}
	if n := asked() - before; n != 2 {
		t.Errorf("idp was asked %d times: the address that is kept here is none of its business", n)
	}
	i.browser().must("AccountService/SignIn", said{"email": "bob@example.org", "password": first})
	if n := asked() - before; n != 2 {
		t.Error("idp was asked about an account that is kept here")
	}

	// Who is protected better goes on there, and comes back to where they wanted to be.
	i.idp.Set(oidctest.Switches{Claims: map[string]any{"sub": "ada", "email": "ada@example.org"}, RedirectToWeb: true})
	b = i.browser()
	in = b.must("AccountService/SignIn", said{"email": "ada@example.org", "password": oidctest.Password, "next": "/dsa"})
	if in["account"] != nil || in.text("address") == "" {
		t.Fatalf("%v", in)
	}
	b.refused("unauthenticated", "AccountService/GetMe", nil)
	if to := b.back(in.text("address")); to != "/dsa" {
		t.Errorf("back from there: %s", to)
	}
	b.me()

	// Somebody new is asked, as after the way there.
	i.as("new", "new@example.org", "New")
	b = i.browser()
	if in = b.must("AccountService/SignIn", said{"email": "new@example.org", "password": oidctest.Password}); in.at("newcomer") != true {
		t.Fatalf("%v", in)
	}
	b.must("AccountService/JoinAsNewcomer", nil)
	b.me()

	// idp may not allow it; then nobody learns that it was asked.
	i.idp.Set(oidctest.Switches{ChallengeSays: &oidctest.Says{Status: 400, Body: map[string]string{"error": "unauthorized_client"}}})
	if text := i.browser().refused("unauthenticated", "AccountService/SignIn", said{"email": "ada@example.org", "password": oidctest.Password}); !words[text] {
		t.Error(text)
	}
	i.idp.Set(oidctest.Switches{ChallengeSays: &oidctest.Says{Status: 429, Body: map[string]string{"error": "slow_down"}}})
	i.browser().refused("resource_exhausted", "AccountService/SignIn", said{"email": "ada@example.org", "password": oidctest.Password})
}

func TestIdpChangesThePassword(t *testing.T) {
	i := install(t, nil)
	b, other := i.opened("ada", "ada@example.org"), i.browser()
	other.must("AccountService/SignIn", said{"email": "ada@example.org", "password": oidctest.Password})
	change := said{"currentPassword": oidctest.Password, "newPassword": "another password"}
	b.refused("invalid_argument", "AccountService/ChangePassword", said{"currentPassword": "wrong", "newPassword": "another password"})
	b.refused("invalid_argument", "AccountService/ChangePassword", said{"currentPassword": oidctest.Password, "newPassword": "short"})
	i.idp.Set(oidctest.Switches{RedirectToWeb: true})
	if there := b.must("AccountService/ChangePassword", change).text("address"); there != i.idp.URL+"/account" {
		t.Errorf("their own page: %q", there)
	}
	i.as("ada", "ada@example.org", "Ada")
	b.must("AccountService/ChangePassword", change)
	soon(t, "the other session is over", func() bool { _, code := other.call("AccountService/GetMe", nil); return code == "unauthenticated" })
	b.me()
	other.must("AccountService/SignIn", said{"email": "ada@example.org", "password": "another password"})
}

func TestIdpMoves(t *testing.T) {
	i := install(t, nil)
	b, first := i.signedIn("ada@example.org", true)
	second := i.browser()
	second.must("AccountService/SignIn", said{"email": "ada@example.org", "password": first})
	before := b.me()
	b.solve()

	b.refused("invalid_argument", "AccountService/BeginMove", said{"password": "wrong"})
	begin := func() string { return b.must("AccountService/BeginMove", said{"password": first}).text("address") }
	unchanged := func(why string) {
		t.Helper()
		if me := b.me(); me.text("account.keptBy") != "" || me.at("account.hasPassword") != true {
			t.Errorf("%s: %v", why, me)
		}
	}
	// A sign-in there is not a yes.
	i.idp.Set(oidctest.Switches{Claims: map[string]any{"sub": "ada", "email": "ada@there.example", "idp_purpose": nil}})
	if to := b.back(begin()); to != "/account?problem=idp_refused" {
		t.Errorf("nobody said yes: %s", to)
	}
	unchanged("nobody said yes")
	i.idp.Set(oidctest.Switches{Claims: map[string]any{"sub": "ada", "email": "ada@there.example"}, Answer: map[string]any{"error": "access_denied", "code": nil}})
	if to := b.back(begin()); to != "/account?problem=idp_cancelled" {
		t.Errorf("no: %s", to)
	}
	unchanged("they said no")
	// Not in another browser, though it is signed in.
	i.as("ada", "ada@there.example", "There")
	callback := "/auth/idp/callback?" + strings.TrimPrefix(i.idp.Visit(begin()), "?")
	thief, _ := i.signedIn("thief@example.org", false)
	if to := thief.open(callback); to != "/login?problem=idp_interrupted" {
		t.Errorf("another browser: %s", to)
	}
	unchanged("another browser came back")

	if to := b.back(begin()); to != "/account?done=moved" {
		t.Fatalf("moving: %s", to)
	}
	moved := b.me()
	if moved.text("account.id") != before.text("account.id") || moved.text("account.email") != "ada@there.example" || moved.at("account.hasPassword") == true || moved.text("account.keptBy") == "" {
		t.Errorf("%v", moved)
	}
	if q := i.idp.Said("/par"); !strings.HasPrefix(movingOf(q), "$argon2id$v=19$m=19456,t=2,p=1$") {
		t.Errorf("the password does not go along: %v", q)
	}
	if !b.solved() {
		t.Error("the work is gone")
	}
	second.refused("unauthenticated", "AccountService/GetMe", nil)
	i.browser().refused("unauthenticated", "AccountService/SignIn", said{"email": "ada@example.org", "password": first})
	b.refused("failed_precondition", "AccountService/BeginMove", said{"password": first})
	b.refused("failed_precondition", "AccountService/DisconnectIdp", nil)
	eventually(t, "idp hears who is an admin", func() bool { return slices.Equal(i.idp.Compared().Administrators, []string{"ada"}) })
	if n := i.idp.Compared().KeptHere; n == nil || *n != 1 {
		t.Errorf("kept here: %v", n)
	}

	// Somebody there who has an account here cannot keep a second one.
	bob, bobs := i.signedIn("bob@example.org", false)
	if to := bob.back(bob.must("AccountService/BeginMove", said{"password": bobs}).text("address")); to != "/account?problem=idp_taken" {
		t.Errorf("twice: %s", to)
	}
	// Then she wants to go: a session that is old enough says too little.
	if _, err := i.db.Exec(t.Context(), `UPDATE sessions SET created_at = now() - interval '16 minutes'`); err != nil {
		t.Fatal(err)
	}
	b.refused("failed_precondition", "AccountService/DeleteAccount", said{"email": "ada@there.example"})
}

// movingOf finds the hash in what KataLab pushed to idp.
func movingOf(q url.Values) string {
	for _, values := range q {
		for _, v := range values {
			if at := strings.Index(v, "$argon2id$"); at >= 0 {
				return v[at:]
			}
		}
	}
	return ""
}

func TestIdpGivesBack(t *testing.T) {
	i := install(t, nil)
	b, _ := i.moved("ada@example.org", "ada", false)
	other := i.browser()
	other.must("AccountService/SignIn", said{"email": "ada@example.org", "password": oidctest.Password})
	begin := func() string { return b.must("AccountService/BeginTakeBack", nil).text("address") }
	b.refused("not_found", "AccountService/TakeBack", said{"newPassword": password})

	i.as("somebody", "else@example.org", "Else")
	if to := b.back(begin()); to != "/account?problem=idp_somebody_else" {
		t.Errorf("somebody else: %s", to)
	}
	i.as("ada", "ada@example.org", "Ada")
	if to := b.back(begin()); to != "/account/take-back" {
		t.Fatalf("back: %s", to)
	}
	if who := b.must("AccountService/GetTakeBack", nil); who.text("email") != "ada@example.org" {
		t.Errorf("%v", who)
	}
	// Until the password is there idp keeps it.
	b.refused("invalid_argument", "AccountService/TakeBack", said{"newPassword": "short"})
	if b.me().text("account.keptBy") == "" {
		t.Error("nobody keeps the account now")
	}
	b.must("AccountService/TakeBack", said{"newPassword": password})
	if me := b.me(); me.text("account.keptBy") != "" || me.at("account.hasIdp") == true || me.at("account.hasPassword") != true {
		t.Errorf("%v", me)
	}
	other.refused("unauthenticated", "AccountService/GetMe", nil)
	eventually(t, "idp forgets her", func() bool {
		return !slices.Contains(i.idp.Compared().Accounts, "ada")
	})
	b.me() // hangs on nothing there any more
	asked := i.idp.Asked("/oauth/challenge")
	i.browser().must("AccountService/SignIn", said{"email": "ada@example.org", "password": password})
	if i.idp.Asked("/oauth/challenge") != asked {
		t.Error("idp was asked about an account that is kept here")
	}
}

// silence is as if idp had not been heard for so long, and is not heard now.
func (i *installation) silence(since time.Duration) {
	i.t.Helper()
	i.stop()
	i.idp.Set(oidctest.Switches{Down: true})
	i.down = true
	sealed, err := box.New(secretKey)
	if err != nil {
		i.t.Fatal(err)
	}
	var value []byte
	if err := i.db.QueryRow(i.t.Context(), `SELECT value FROM idp_state WHERE name = 'watch'`).Scan(&value); err != nil {
		i.t.Fatal(err)
	}
	text, err := sealed.Open("watch", value)
	if err != nil {
		i.t.Fatal(err)
	}
	var kept map[string]any
	if err := json.Unmarshal([]byte(text), &kept); err != nil || kept["fresh_at"] == nil {
		i.t.Fatal(text, err)
	}
	kept["fresh_at"] = time.Now().Add(-since).Unix()
	changed, _ := json.Marshal(kept)
	if _, err := i.db.Exec(i.t.Context(), `UPDATE idp_state SET value = $1 WHERE name = 'watch'`, sealed.Seal("watch", string(changed))); err != nil {
		i.t.Fatal(err)
	}
	i.start()
}

func TestIdpIsSilent(t *testing.T) {
	i := install(t, nil)
	admin, _ := i.moved("ada@example.org", "ada", true)
	here, first := i.signedIn("bob@example.org", true)

	i.silence(20 * time.Minute)
	me := admin.me()
	if me.text("silent") == "" || me.at("account.isAdmin") != true {
		t.Errorf("%v", me)
	}
	admin.must("CourseService/ListCourses", nil)
	for _, what := range []string{"AccountService/ListAccounts", "PracticeService/GetPracticeSettings", "TutorAdminService/GetTutorAdmin"} {
		admin.refused("unavailable", what, nil)
	}
	admin.must("AccountService/GetConnection", nil) // that is when somebody looks
	admin.refused("unavailable", "AccountService/BeginTakeBack", nil)
	here.must("AccountService/ListAccounts", nil)
	// Wrong is wrong, and nobody hears who keeps what.
	words := map[string]bool{}
	for _, email := range []string{"ada@example.org", "bob@example.org", "nobody@example.org"} {
		words[i.browser().refused("unauthenticated", "AccountService/SignIn", said{"email": email, "password": "wrong"})] = true
	}
	if len(words) != 1 {
		t.Errorf("%v", words)
	}
	i.browser().must("AccountService/SignIn", said{"email": "bob@example.org", "password": first})
	if to := i.browser().open("/auth/idp/start"); to != "/login?problem=idp_offline" {
		t.Errorf("the button: %s", to)
	}

	i.silence(25 * time.Hour)
	admin.refused("unavailable", "AccountService/GetMe", nil)
	here.must("AccountService/ListAccounts", nil)

	i.as("ada", "ada@example.org", "Ada")
	eventually(t, "it goes on by itself", func() bool { _, code := admin.call("AccountService/ListAccounts", nil); return code == "" })
}

// A design task needs no runner: whoever thinks it is done ticks it.
const task = "system-design/link-shortener"

func (b *browser) solve() {
	b.i.t.Helper()
	b.must("CourseService/TickDesign", said{"exerciseId": task})
}

func (b *browser) solved() bool {
	b.i.t.Helper()
	return b.must("CourseService/GetExercise", said{"id": task}).text("work.state") == "WORK_STATE_SOLVED"
}

func TestIdpAndTheWorkOfAGuest(t *testing.T) {
	i := install(t, nil)
	for name, enter := range map[string]func(*browser){
		"a new account": func(b *browser) {
			i.as("one", "one@example.org", "One")
			if to := b.back(b.open("/auth/idp/start?signup=1")); to != "/" {
				t.Errorf("opened: %s", to)
			}
			i.told("one")
		},
		"asked first": func(b *browser) {
			i.as("two", "two@example.org", "Two")
			b.back(b.open("/auth/idp/start"))
			b.must("AccountService/JoinAsNewcomer", nil)
			i.told("two")
		},
		"typed here": func(b *browser) {
			i.opened("three", "three@example.org")
			b.must("AccountService/SignIn", said{"email": "three@example.org", "password": oidctest.Password})
		},
		"connected with an account of here": func(b *browser) {
			first := i.account("four@example.org", false)
			i.as("four", "four@there.example", "Four")
			b.back(b.open("/auth/idp/start"))
			b.must("AccountService/LinkNewcomer", said{"email": "four@example.org", "password": first})
			i.told("four")
		},
	} {
		b := i.browser()
		b.solve()
		enter(b)
		if b.solved() {
			t.Errorf("%s: it was there before", name)
		}
		b.must("CourseService/AdoptGuest", nil)
		if !b.solved() {
			t.Errorf("%s: the work of the guest is gone", name)
		}
	}
}

func TestIdpIsConnectedByAnAdmin(t *testing.T) {
	i := install(t, func(c *config.Config, _ *oidctest.Provider) { c.IdpLine = "" })
	admin, first := i.signedIn("ada@example.org", true)
	learner, _ := i.signedIn("bob@example.org", false)
	learner.refused("permission_denied", "AccountService/GetConnection", nil)
	if c := admin.must("AccountService/GetConnection", nil); c.text("lineFrom") != "LINE_FROM_PAGE" || c.text("connection.state") != "CONNECTION_STATE_OFF" {
		t.Errorf("%v", c)
	}
	if site := i.browser().must("SiteService/GetSite", nil); site.text("idp") != "" {
		t.Errorf("%v", site)
	}
	if to := i.browser().open("/auth/idp/start"); to != "/login?problem=idp_failed" {
		t.Errorf("%s", to)
	}
	admin.refused("failed_precondition", "AccountService/BeginMove", said{"password": first})
	admin.refused("invalid_argument", "AccountService/ConnectWithLine", said{"line": i.idp.Line(), "password": "wrong"})
	admin.refused("invalid_argument", "AccountService/ConnectWithLine", said{"line": "nonsense", "password": first})
	learner.refused("permission_denied", "AccountService/ConnectWithLine", said{"line": i.idp.Line(), "password": first})

	// A line without a key asks, and an administrator there says yes.
	i.idp.Set(oidctest.Switches{MayAsk: true})
	c := admin.must("AccountService/ConnectWithLine", said{"line": i.idp.URL, "password": first})
	if c.text("connection.state") != "CONNECTION_STATE_ASKING" || c.text("connection.code") != oidctest.Code {
		t.Fatalf("%v", c)
	}
	i.idp.Approve()
	eventually(t, "connected", func() bool {
		return admin.must("AccountService/GetConnection", nil).text("connection.state") == "CONNECTION_STATE_CONNECTED"
	})
	if site := i.browser().must("SiteService/GetSite", nil); site.text("idpAddress") != i.idp.URL || "http://"+site.text("idp") != i.idp.URL {
		t.Errorf("%v", site)
	}
	i.opened("eve", "eve@example.org").me()
	// It is remembered over a new start.
	i.stop()
	i.start()
	eventually(t, "still connected", func() bool {
		return admin.must("AccountService/GetConnection", nil).text("connection.state") == "CONNECTION_STATE_CONNECTED"
	})
}

// Google stays a way into an account that moves. But it finds and makes only accounts
// that are kept here, and idp has a say in its sessions, too.
func TestIdpBesideGoogle(t *testing.T) {
	google := oidctest.New()
	defer google.Close()
	i := install(t, func(c *config.Config, _ *oidctest.Provider) {
		s := google.Settings("")
		c.GoogleIssuer, c.GoogleID, c.GoogleSecret = google.URL, s.ClientID, string(s.ClientSecret)
	})
	byGoogle := func(sub, email string) (*browser, string) {
		t.Helper()
		google.Set(oidctest.Switches{Claims: map[string]any{"sub": sub, "email": email, "hd": "example.org"}})
		b := i.browser()
		to := b.open("/auth/google/start?next=/account")
		return b, b.open("/auth/google/callback?" + strings.TrimPrefix(google.Visit(to), "?"))
	}

	b, to := byGoogle("g-ada", "ada@example.org")
	if to != "/account" {
		t.Fatalf("a new account from Google: %s", to)
	}
	// There is no password to move, so a sign-in of now has to do.
	id := b.me().text("account.id")
	i.as("ada", "ada@example.org", "There")
	if to := b.back(b.must("AccountService/BeginMove", nil).text("address")); to != "/account?done=moved" {
		t.Fatalf("moving: %s", to)
	}
	i.told("ada")
	b, to = byGoogle("g-ada", "ada@example.org")
	if me := b.me(); to != "/account" || me.text("account.id") != id || me.text("account.keptBy") == "" {
		t.Errorf("Google goes on: %s, %v", to, me)
	}
	i.idp.CloseAccount("ada")
	soon(t, "closed at idp", func() bool { _, code := b.call("AccountService/GetMe", nil); return code == "permission_denied" })
	if _, to = byGoogle("g-ada", "ada@example.org"); to != "/login?problem=google_idp_says_no" {
		t.Errorf("Google does not get around idp: %s", to)
	}

	// Whoever has the address at Google does not get what idp keeps.
	i.opened("bob", "bob@example.org")
	if _, to = byGoogle("g-bob", "bob@example.org"); to != "/login?problem=google_kept" {
		t.Errorf("by address: %s", to)
	}
}

// Another secret key must not look like no connection: idp would be asked again, or
// nobody would know whose accounts it keeps.
func TestIdpWithAnotherSecretKey(t *testing.T) {
	i := install(t, nil)
	i.stop()
	i.stop = func() {}
	i.cfg.SecretKey = "another secret key, long enough too"
	if _, err := server.New(t.Context(), i.cfg, i.db, nil); err == nil || !strings.Contains(err.Error(), "KATALAB_SECRET_KEY") {
		t.Errorf("%v", err)
	}
}

// Whoever connected their account when the client was configured by hand (spec 014)
// comes in over the line, too: it is the same idp and the same person.
func TestIdpFollowsTheClientByHand(t *testing.T) {
	i := install(t, func(c *config.Config, idp *oidctest.Provider) {
		s := idp.Settings("http://127.0.0.1/auth/idp/callback")
		c.IdpLine, c.IdpIssuer, c.IdpID, c.IdpSecret, c.IdpLabel = "", s.Issuer, s.ClientID, string(s.ClientSecret), "My ID"
	})
	b, _ := i.signedIn("ada@example.org", true)
	if c := b.must("AccountService/GetConnection", nil); c.text("lineFrom") != "LINE_FROM_SETTINGS" {
		t.Errorf("%v", c)
	}
	if site := b.must("SiteService/GetSite", nil); site.text("idp") != "My ID" || site.text("idpAddress") != "" {
		t.Errorf("%v", site)
	}
	who := account.Subject{Issuer: i.idp.URL, Sub: "ada"}
	people := server.Accounts(i.db)
	all, err := people.Store.List(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	if err := people.Store.LinkIdp(t.Context(), all[0].ID, who, nil); err != nil {
		t.Fatal(err)
	}
	i.as("ada", "ada@there.example", "There")
	byHand := i.browser()
	if to := byHand.back(byHand.open("/auth/idp/start?next=/dsa")); to != "/dsa" {
		t.Fatalf("by hand: %s", to)
	}

	i.stop()
	i.cfg.IdpIssuer, i.cfg.IdpID, i.cfg.IdpSecret, i.cfg.IdpLine = "", "", "", i.idp.Line()
	i.start()
	eventually(t, "nobody is signed out", func() bool { _, code := byHand.call("AccountService/GetMe", nil); return code == "" })
	byLine := i.browser()
	if to := byLine.back(byLine.open("/auth/idp/start?next=/dsa")); to != "/dsa" {
		t.Fatalf("by the line: %s", to)
	}
	if me := byLine.me(); me.text("account.email") != "ada@example.org" || me.text("account.keptBy") != "" {
		t.Errorf("%v", me)
	}
	// And now idp has a say in the older session, too.
	i.idp.CloseAccount("ada")
	soon(t, "closed there", func() bool { _, code := byHand.call("AccountService/GetMe", nil); return code == "permission_denied" })
}

// The way in without idp, and the way out of it.
func TestWithoutIdp(t *testing.T) {
	i := install(t, nil)
	b, _ := i.moved("ada@example.org", "ada", false)
	twin := i.opened("bob", "bob@example.org")
	i.account("carl@example.org", false)
	linked, theirs := i.signedIn("dora@example.org", true)
	i.as("dora", "dora@example.org", "Dora")
	linked.back(linked.must("AccountService/BeginLink", said{"password": theirs}).text("address"))
	i.told("dora")
	doras := i.browser() // one session of her password, one of idp
	doras.back(doras.open("/auth/idp/start"))
	doras.me()
	i.idp.Rename("bob", claims("carl@example.org", "Bob"))
	soon(t, "the address of somebody here", func() bool { return twin.me().text("account.email") == "carl@example.org" })
	i.idp.Set(oidctest.Switches{Down: true})

	people := server.Accounts(i.db)
	rescue, first, err := people.Create(t.Context(), "rescue@example.org", "Rescue", true, "24h")
	if err != nil || rescue.EndsAt.Sub(rescue.CreatedAt) != 24*time.Hour {
		t.Fatalf("%+v, %v", rescue, err)
	}
	admin := i.browser()
	in := admin.must("AccountService/SignIn", said{"email": "rescue@example.org", "password": first})
	if in.text("account.endsAt") == "" {
		t.Errorf("%v", in)
	}
	admin.must("AccountService/ListAccounts", nil)
	admin.refused("failed_precondition", "AccountService/BeginMove", said{"password": first})
	admin.refused("failed_precondition", "AccountService/BeginLink", said{"password": first})

	done, err := people.TakeAllBack(t.Context())
	if err != nil || len(done) != 2 || done[0].Email != "ada@example.org" || done[0].Password == "" || done[1].Email != "carl@example.org" || done[1].Password != "" {
		t.Fatalf("%+v, %v", done, err)
	}
	i.stop()
	i.cfg.IdpLine = ""
	i.start()
	if site := b.must("SiteService/GetSite", nil); site.text("idp") != "" {
		t.Errorf("still connected: %v", site)
	}
	// Whoever was only connected has their password, and idp has no say any more.
	linked.must("AccountService/ListAccounts", nil)
	doras.refused("unauthenticated", "AccountService/GetMe", nil)
	b.refused("unauthenticated", "AccountService/GetMe", nil)
	b.must("AccountService/SignIn", said{"email": "ada@example.org", "password": done[0].Password})
	if me := b.me(); me.text("account.keptBy") != "" {
		t.Errorf("%v", me)
	}

	if _, err := i.db.Exec(t.Context(), `UPDATE accounts SET ends_at = now() WHERE ends_at IS NOT NULL`); err != nil {
		t.Fatal(err)
	}
	admin.refused("unauthenticated", "AccountService/GetMe", nil)
	i.browser().refused("unauthenticated", "AccountService/SignIn", said{"email": "rescue@example.org", "password": first})
}

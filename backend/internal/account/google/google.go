// Package google signs people in at Google with OpenID Connect: the
// authorisation code flow with PKCE.
package google

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"strings"
	"sync"
	"time"

	"katalab/internal/account"
	"katalab/internal/kernel"
)

// Issuer is Google. Tests use one of their own.
const Issuer = "https://accounts.google.com"

// Client implements account.Google.
type Client struct {
	issuer, id, secret, redirect string
	http                         *http.Client

	mu   sync.Mutex
	ends *endpoints
}

type endpoints struct {
	Issuer string `json:"issuer"`
	Auth   string `json:"authorization_endpoint"`
	Token  string `json:"token_endpoint"`
}

var _ account.Google = (*Client)(nil)

// New returns a client; redirect is our address Google sends people back to.
func New(issuer, id, secret, redirect string) *Client {
	return &Client{issuer: strings.TrimRight(issuer, "/"), id: id, secret: secret, redirect: redirect, http: &http.Client{
		Timeout:       10 * time.Second,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}
}

func (c *Client) json(req *http.Request, into any) error {
	res, err := c.http.Do(req)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	body, err := io.ReadAll(io.LimitReader(res.Body, 1<<20))
	if err != nil {
		return err
	}
	if res.StatusCode != http.StatusOK {
		return fmt.Errorf("%s answered %d", req.URL.Host, res.StatusCode)
	}
	return json.Unmarshal(body, into)
}

func (c *Client) discover(ctx context.Context) (endpoints, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.ends != nil {
		return *c.ends, nil
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.issuer+"/.well-known/openid-configuration", nil)
	if err != nil {
		return endpoints{}, err
	}
	var e endpoints
	if err := c.json(req, &e); err != nil {
		return e, err
	}
	if e.Issuer != c.issuer || e.Auth == "" || e.Token == "" {
		return e, errors.New("the description of the provider does not fit")
	}
	c.ends = &e
	return e, nil
}

func away(err error) error {
	return fmt.Errorf("%w: %w", kernel.Fail(kernel.Unavailable, "Google cannot be reached; try again later"), err)
}

// Begin implements account.Google.
func (c *Client) Begin(ctx context.Context) (string, account.Attempt, error) {
	e, err := c.discover(ctx)
	if err != nil {
		return "", account.Attempt{}, away(err)
	}
	// rand.Text has 26 characters; a verifier needs 43 at least.
	a := account.Attempt{State: rand.Text(), Nonce: rand.Text(), Verifier: rand.Text() + rand.Text()}
	challenge := sha256.Sum256([]byte(a.Verifier))
	q := url.Values{
		"client_id": {c.id}, "redirect_uri": {c.redirect}, "response_type": {"code"}, "scope": {"openid email profile"},
		"state": {a.State}, "nonce": {a.Nonce}, "prompt": {"select_account"},
		"code_challenge": {base64.RawURLEncoding.EncodeToString(challenge[:])}, "code_challenge_method": {"S256"},
	}
	return e.Auth + "?" + q.Encode(), a, nil
}

type claims struct {
	Issuer   string `json:"iss"`
	Audience string `json:"aud"`
	Expires  int64  `json:"exp"`
	Nonce    string `json:"nonce"`
	Sub      string `json:"sub"`
	Email    string `json:"email"`
	Verified bool   `json:"email_verified"`
	Name     string `json:"name"`
}

// Finish implements account.Google.
func (c *Client) Finish(ctx context.Context, a account.Attempt, state, code string) (account.Identity, error) {
	if a.State == "" || state != a.State || code == "" {
		return account.Identity{}, kernel.Fail(kernel.Invalid, "the sign-in was interrupted; please try again")
	}
	e, err := c.discover(ctx)
	if err != nil {
		return account.Identity{}, away(err)
	}
	form := url.Values{
		"grant_type": {"authorization_code"}, "code": {code}, "redirect_uri": {c.redirect},
		"client_id": {c.id}, "client_secret": {c.secret}, "code_verifier": {a.Verifier},
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, e.Token, strings.NewReader(form.Encode()))
	if err != nil {
		return account.Identity{}, err
	}
	req.Header.Set("Content-Type", "application/x-www-form-urlencoded")
	var answer struct {
		IDToken string `json:"id_token"`
	}
	if err := c.json(req, &answer); err != nil {
		return account.Identity{}, away(err)
	}
	return c.identity(answer.IDToken, a.Nonce, time.Now())
}

// identity reads an ID token. Its signature is not checked: it came straight
// from the issuer over TLS, and OpenID Connect Core 3.1.3.7 accepts that
// instead.
func (c *Client) identity(token, nonce string, now time.Time) (account.Identity, error) {
	bad := func(why string) (account.Identity, error) {
		return account.Identity{}, fmt.Errorf("ID token: %s", why)
	}
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return bad("not a token")
	}
	raw, err := base64.RawURLEncoding.DecodeString(parts[1])
	if err != nil {
		return bad("not base64")
	}
	var t claims
	if err := json.Unmarshal(raw, &t); err != nil {
		return bad(err.Error())
	}
	switch {
	case t.Issuer != c.issuer && "https://"+t.Issuer != c.issuer:
		return bad("wrong issuer")
	case t.Audience != c.id:
		return bad("for somebody else")
	case !now.Before(time.Unix(t.Expires, 0)):
		return bad("expired")
	case nonce == "" || t.Nonce != nonce:
		return bad("of another sign-in")
	case t.Sub == "":
		return bad("without a person")
	}
	return account.Identity{Sub: t.Sub, Email: t.Email, Name: t.Name, Verified: t.Verified}, nil
}

// Package idp signs people in at an OpenID Connect provider: the authorisation
// code flow with PKCE. It knows the provider by its issuer only, and says
// nothing about a person but what the provider calls them.
package idp

import (
	"context"
	"crypto/rand"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"sync"
	"time"

	"github.com/coreos/go-oidc/v3/oidc"
	"golang.org/x/oauth2"

	"katalab/internal/account"
	"katalab/internal/kernel"
)

const (
	// keptFor is how long the provider's description counts. Short, because
	// asking again is how the button notices that the provider is gone.
	keptFor = time.Minute
	// failedFor is how long a provider that did not answer is left alone:
	// anybody may use the button.
	failedFor = 10 * time.Second
	timeout   = 5 * time.Second
)

// Client implements account.Idp.
type Client struct {
	issuer, id, secret, redirect string
	http                         *http.Client

	// mu is held while asking, so that one visitor asks and the others wait
	// for the same answer.
	mu    sync.Mutex
	asked time.Time
	known *provider
	err   error
}

type provider struct {
	*oidc.Provider
	// style is how we prove ourselves at the token endpoint.
	style oauth2.AuthStyle
	// namesItself: its answers say who sent them (RFC 9207).
	namesItself bool
}

var _ account.Idp = (*Client)(nil)

// New returns a client; redirect is our address the provider sends people back
// to.
func New(issuer, id, secret, redirect string) *Client {
	return &Client{issuer: issuer, id: id, secret: secret, redirect: redirect, http: &http.Client{
		Timeout: timeout,
		// A redirect could carry the secret somewhere else.
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}
}

func away(err error) error {
	return fmt.Errorf("%w: %w", kernel.Fail(kernel.Unavailable, "the identity provider cannot be reached; try again later"), err)
}

// discover returns the provider's description of itself.
func (c *Client) discover(ctx context.Context) (*provider, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	age := time.Since(c.asked)
	if c.known != nil && age < keptFor || c.err != nil && age < failedFor {
		return c.known, c.err
	}
	p, err := c.ask(ctx)
	if err != nil {
		err = away(err)
		if ctx.Err() != nil { // the browser gave up, which says nothing about the provider
			return nil, err
		}
	}
	c.asked, c.known, c.err = time.Now(), p, err
	return p, err
}

func (c *Client) ask(ctx context.Context) (*provider, error) {
	op, err := oidc.NewProvider(oidc.ClientContext(ctx, c.http), c.issuer)
	if err != nil {
		return nil, err
	}
	var d struct {
		Auth        string   `json:"authorization_endpoint"`
		Token       string   `json:"token_endpoint"`
		Keys        string   `json:"jwks_uri"`
		Methods     []string `json:"token_endpoint_auth_methods_supported"`
		NamesItself bool     `json:"authorization_response_iss_parameter_supported"`
	}
	if err := op.Claims(&d); err != nil {
		return nil, err
	}
	for _, u := range []string{d.Auth, d.Token, d.Keys} {
		// In the clear only if the provider itself is, which is one on this
		// machine (config).
		if !strings.HasPrefix(u, "https://") && (!strings.HasPrefix(u, "http://") || strings.HasPrefix(c.issuer, "https://")) {
			return nil, fmt.Errorf("its endpoint %q is not https", u)
		}
	}
	// Said outright: trying both would show the provider the code twice, and it
	// works once.
	p := &provider{Provider: op, style: oauth2.AuthStyleInHeader, namesItself: d.NamesItself}
	if len(d.Methods) > 0 && !slices.Contains(d.Methods, "client_secret_basic") {
		p.style = oauth2.AuthStyleInParams
	}
	return p, nil
}

// client is what the library calls the provider with. "openid" is all we ask
// for: no name and no address.
func (c *Client) client(p *provider) *oauth2.Config {
	ends := p.Endpoint()
	ends.AuthStyle = p.style
	return &oauth2.Config{ClientID: c.id, ClientSecret: c.secret, Endpoint: ends, RedirectURL: c.redirect, Scopes: []string{oidc.ScopeOpenID}}
}

// Begin implements account.Idp.
func (c *Client) Begin(ctx context.Context, again bool) (string, account.Attempt, error) {
	p, err := c.discover(ctx)
	if err != nil {
		return "", account.Attempt{}, err
	}
	a := account.Attempt{State: rand.Text(), Nonce: rand.Text(), Verifier: oauth2.GenerateVerifier()}
	opts := []oauth2.AuthCodeOption{oidc.Nonce(a.Nonce), oauth2.S256ChallengeOption(a.Verifier)}
	if again {
		opts = append(opts, oauth2.SetAuthURLParam("prompt", "login"))
	}
	return c.client(p).AuthCodeURL(a.State, opts...), a, nil
}

// Finish implements account.Idp. That the state fits has been checked.
func (c *Client) Finish(ctx context.Context, a account.Attempt, answer account.Answer) (account.Subject, error) {
	nobody := account.Subject{}
	p, err := c.discover(ctx)
	if err != nil {
		return nobody, err
	}
	if answer.Issuer != c.issuer && (answer.Issuer != "" || p.namesItself) {
		return nobody, fmt.Errorf("the answer comes from %.80q", answer.Issuer)
	}
	if answer.Error != "" || answer.Code == "" {
		return nobody, fmt.Errorf("%w: %.80q", account.ErrIdpRefused, answer.Error)
	}
	token, err := c.client(p).Exchange(oidc.ClientContext(ctx, c.http), answer.Code, oauth2.VerifierOption(a.Verifier))
	if re := (*oauth2.RetrieveError)(nil); errors.As(err, &re) {
		// Without its body, which may repeat what we sent.
		err = fmt.Errorf("the token endpoint answered %d %.80q", re.Response.StatusCode, re.ErrorCode)
		if re.Response.StatusCode < http.StatusInternalServerError {
			return nobody, err
		}
	}
	if err != nil {
		return nobody, away(err)
	}
	raw, _ := token.Extra("id_token").(string)
	// The signature by a key the provider publishes, issuer, audience, expiry.
	t, err := p.Verifier(&oidc.Config{ClientID: c.id}).Verify(ctx, raw)
	if err != nil {
		return nobody, fmt.Errorf("ID token: %w", err)
	}
	var claims struct {
		Party string `json:"azp"`
	}
	if err := t.Claims(&claims); err != nil {
		return nobody, fmt.Errorf("ID token: %w", err)
	}
	switch {
	case a.Nonce == "" || t.Nonce != a.Nonce:
		return nobody, errors.New("ID token: of another sign-in")
	case claims.Party != c.id && (claims.Party != "" || len(t.Audience) > 1):
		return nobody, errors.New("ID token: for somebody else")
	case t.Subject == "":
		return nobody, errors.New("ID token: without a person")
	}
	return account.Subject{Issuer: t.Issuer, Sub: t.Subject}, nil
}

package idp

import (
	"context"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"errors"
	"math/big"
	"net/http"
	"net/http/httptest"
	"net/url"
	"strings"
	"testing"
	"time"

	"katalab/internal/account"
	"katalab/internal/kernel"
)

const (
	clientID = "katalab"
	secret   = "a+secret/with:signs"
	redirect = "https://kata.test/auth/idp/callback"
)

// fake is an OpenID provider. It signs what the test gives it.
type fake struct {
	*httptest.Server
	key *ecdsa.PrivateKey
	// about is its description of itself, token what the token endpoint does.
	about map[string]any
	token http.HandlerFunc
	asked int
}

func newKey(t *testing.T) *ecdsa.PrivateKey {
	t.Helper()
	k, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	return k
}

func b64(b []byte) string { return base64.RawURLEncoding.EncodeToString(b) }

func answer(w http.ResponseWriter, v any) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(v)
}

func start(t *testing.T) *fake {
	t.Helper()
	f := &fake{key: newKey(t)}
	mux := http.NewServeMux()
	mux.HandleFunc("/.well-known/openid-configuration", func(w http.ResponseWriter, _ *http.Request) {
		f.asked++
		answer(w, f.about)
	})
	mux.HandleFunc("/keys", func(w http.ResponseWriter, _ *http.Request) {
		size := func(n *big.Int) string { return b64(n.FillBytes(make([]byte, 32))) }
		answer(w, map[string]any{"keys": []any{map[string]string{
			"kty": "EC", "crv": "P-256", "alg": "ES256", "use": "sig", "kid": "one", "x": size(f.key.X), "y": size(f.key.Y),
		}}})
	})
	mux.HandleFunc("/token", func(w http.ResponseWriter, r *http.Request) { f.token(w, r) })
	f.Server = httptest.NewServer(mux)
	t.Cleanup(f.Close)
	f.about = map[string]any{
		"issuer": f.URL, "authorization_endpoint": f.URL + "/authorize", "token_endpoint": f.URL + "/token", "jwks_uri": f.URL + "/keys",
		"id_token_signing_alg_values_supported": []string{"ES256"}, "authorization_response_iss_parameter_supported": true,
	}
	return f
}

// sign makes a token; alg "none" has no signature, HS256 is one with the
// secret we share.
func sign(t *testing.T, key *ecdsa.PrivateKey, alg string, claims map[string]any) string {
	t.Helper()
	head, _ := json.Marshal(map[string]string{"alg": alg, "kid": "one"})
	body, _ := json.Marshal(claims)
	text := b64(head) + "." + b64(body)
	if alg != "ES256" {
		return text + "." + b64([]byte("x"))
	}
	sum := sha256.Sum256([]byte(text))
	r, s, err := ecdsa.Sign(rand.Reader, key, sum[:])
	if err != nil {
		t.Fatal(err)
	}
	return text + "." + b64(append(r.FillBytes(make([]byte, 32)), s.FillBytes(make([]byte, 32))...))
}

func TestSignIn(t *testing.T) {
	stranger := newKey(t)
	type try struct {
		f      *fake
		answer account.Answer
		claims map[string]any
		key    *ecdsa.PrivateKey
		alg    string
	}
	for name, c := range map[string]struct {
		change func(*try)
		want   string // part of the error; empty: signed in
	}{
		"as it should be":                {func(*try) {}, ""},
		"several audiences, made for us": {func(v *try) { v.claims["aud"], v.claims["azp"] = []string{clientID, "other"}, clientID }, ""},
		"a provider that does not name itself": {func(v *try) {
			delete(v.f.about, "authorization_response_iss_parameter_supported")
			v.answer.Issuer = ""
		}, ""},

		"another nonce":          {func(v *try) { v.claims["nonce"] = "x" }, "another sign-in"},
		"no nonce":               {func(v *try) { delete(v.claims, "nonce") }, "another sign-in"},
		"another audience":       {func(v *try) { v.claims["aud"] = "other" }, "audience"},
		"made for another":       {func(v *try) { v.claims["azp"] = "other" }, "somebody else"},
		"audiences without azp":  {func(v *try) { v.claims["aud"] = []string{clientID, "other"} }, "somebody else"},
		"another issuer":         {func(v *try) { v.claims["iss"] = "https://evil.test" }, "issued by a different provider"},
		"expired":                {func(v *try) { v.claims["exp"] = time.Now().Add(-time.Second).Unix() }, "expired"},
		"without a person":       {func(v *try) { v.claims["sub"] = "" }, "without a person"},
		"a key of somebody else": {func(v *try) { v.key = stranger }, "ID token"},
		"no signature":           {func(v *try) { v.alg = "none" }, "ID token"},
		"signed with the secret": {func(v *try) { v.alg = "HS256" }, "ID token"},
		"the answer of another":  {func(v *try) { v.answer.Issuer = "https://evil.test" }, "the answer comes from"},
		"an answer of nobody":    {func(v *try) { v.answer.Issuer = "" }, "the answer comes from"},
		"no code":                {func(v *try) { v.answer.Code = "" }, "did not sign you in"},
		"another code":           {func(v *try) { v.answer.Code = "y" }, `400 "invalid_grant"`},
	} {
		t.Run(name, func(t *testing.T) {
			f := start(t)
			cl := New(f.URL, clientID, secret, redirect)
			to, at, err := cl.Begin(t.Context(), false)
			if err != nil {
				t.Fatal(err)
			}
			u, _ := url.Parse(to)
			q := u.Query()
			if q.Get("scope") != "openid" || q.Get("code_challenge_method") != "S256" || q.Get("redirect_uri") != redirect || q.Get("state") != at.State ||
				q.Get("nonce") != at.Nonce || q.Has("prompt") || !strings.HasPrefix(to, f.URL+"/authorize?") {
				t.Fatalf("sent to %s", to)
			}
			v := &try{f: f, key: f.key, alg: "ES256", answer: account.Answer{State: at.State, Code: "x", Issuer: f.URL},
				claims: map[string]any{"iss": f.URL, "sub": "s-1", "aud": clientID, "nonce": at.Nonce, "exp": time.Now().Add(time.Minute).Unix()}}
			c.change(v)
			cl.known = nil // the description may have changed
			f.token = func(w http.ResponseWriter, r *http.Request) {
				id, pw, _ := r.BasicAuth()
				id, _ = url.QueryUnescape(id)
				pw, _ = url.QueryUnescape(pw)
				sum := sha256.Sum256([]byte(r.FormValue("code_verifier")))
				if id != clientID || pw != secret || r.FormValue("code") != "x" || r.FormValue("redirect_uri") != redirect || b64(sum[:]) != q.Get("code_challenge") {
					w.Header().Set("Content-Type", "application/json")
					w.WriteHeader(http.StatusBadRequest)
					_, _ = w.Write([]byte(`{"error":"invalid_grant","error_description":"` + secret + `"}`))
					return
				}
				answer(w, map[string]any{"access_token": "a", "token_type": "Bearer", "id_token": sign(t, v.key, v.alg, v.claims)})
			}
			who, err := cl.Finish(t.Context(), at, v.answer)
			if c.want == "" {
				if err != nil || who != (account.Subject{Issuer: f.URL, Sub: "s-1"}) {
					t.Errorf("%+v, %v", who, err)
				}
				return
			}
			if err == nil || !strings.Contains(err.Error(), c.want) || strings.Contains(err.Error(), secret) || who != (account.Subject{}) {
				t.Errorf("%+v, %v; want an error with %q", who, err, c.want)
			}
		})
	}
}

func TestConnectingSignsInAnew(t *testing.T) {
	f := start(t)
	to, _, err := New(f.URL, clientID, secret, redirect).Begin(t.Context(), true)
	if err != nil || !strings.Contains(to, "prompt=login") {
		t.Errorf("%s %v", to, err)
	}
}

// The person may not use KataLab, or has turned back.
func TestRefused(t *testing.T) {
	f := start(t)
	cl := New(f.URL, clientID, secret, redirect)
	_, err := cl.Finish(t.Context(), account.Attempt{Nonce: "n"}, account.Answer{Error: "access_denied", Issuer: f.URL})
	if !errors.Is(err, account.ErrIdpRefused) {
		t.Error(err)
	}
}

func TestOutOfReach(t *testing.T) {
	begin := func(cl *Client) error {
		_, _, err := cl.Begin(t.Context(), false)
		return err
	}
	f := start(t)
	cl := New(f.URL, clientID, secret, redirect)
	if err := begin(cl); err != nil {
		t.Fatal(err)
	}
	about := f.about
	f.about = nil // answers, but with nonsense
	if err := begin(cl); err != nil || f.asked != 1 {
		t.Errorf("within the minute it is not asked again: %v, %d times", err, f.asked)
	}
	cl.asked = cl.asked.Add(-keptFor)
	for range 2 {
		if err := begin(cl); !kernel.Is(err, kernel.Unavailable) {
			t.Errorf("gone: %v", err)
		}
	}
	if f.asked != 2 {
		t.Errorf("one that failed is left alone, not asked %d times", f.asked)
	}
	f.about = about
	cl.asked = cl.asked.Add(-failedFor)
	if err := begin(cl); err != nil {
		t.Errorf("back again: %v", err)
	}

	gone, cancel := context.WithCancel(t.Context())
	cancel()
	cl.asked = cl.asked.Add(-keptFor)
	if _, _, err := cl.Begin(gone, false); err == nil {
		t.Error("the browser has given up")
	}
	if err := begin(cl); err != nil {
		t.Errorf("a browser that gave up says nothing about the provider: %v", err)
	}
}

// Nothing goes to an endpoint in the clear when the provider is not in the
// clear itself, and nothing follows a redirect.
func TestSafeEndpoints(t *testing.T) {
	f := start(t)
	f.about["token_endpoint"] = "ftp://evil.test/token"
	if _, _, err := New(f.URL, clientID, secret, redirect).Begin(t.Context(), false); !kernel.Is(err, kernel.Unavailable) {
		t.Error(err)
	}
	moved := httptest.NewServer(http.RedirectHandler(f.URL+"/.well-known/openid-configuration", http.StatusFound))
	defer moved.Close()
	if _, _, err := New(moved.URL, clientID, secret, redirect).Begin(t.Context(), false); !kernel.Is(err, kernel.Unavailable) {
		t.Error(err)
	}
}

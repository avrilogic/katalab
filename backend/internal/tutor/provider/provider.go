// Package provider asks language models over the network: Anthropic with its
// official client, all others over the chat interface of OpenAI.
package provider

import (
	"context"
	"errors"
	"net"
	"net/http"
	"strings"
	"time"

	"katalab/internal/tutor"
)

// Client implements tutor.Answerer.
type Client struct {
	http *http.Client
	// patience is how long an answer may take altogether.
	patience time.Duration
}

var _ tutor.Answerer = Client{}

// New returns a client. Redirects are not followed and no proxy of the
// environment is used: both would carry the key somewhere else.
func New() Client {
	return Client{
		http: &http.Client{
			Transport: &http.Transport{
				DialContext:           (&net.Dialer{Timeout: 10 * time.Second}).DialContext,
				TLSHandshakeTimeout:   10 * time.Second,
				ResponseHeaderTimeout: 60 * time.Second,
				IdleConnTimeout:       time.Minute,
				ForceAttemptHTTP2:     true,
			},
			CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
		},
		patience: 3 * time.Minute,
	}
}

// errTooLong ends an answer of a server that does not keep to the limit.
var errTooLong = errors.New("the answer is longer than asked for")

// Answer implements tutor.Answerer.
func (c Client) Answer(ctx context.Context, call tutor.Call, words func(string) error) (tutor.Tokens, bool, error) {
	limited, cancel := context.WithTimeoutCause(ctx, c.patience, errors.New("the answer took too long"))
	defer cancel()
	// No token is that long, so only a server that ignores the limit gets here.
	room := call.MaxOutput * 32
	say := func(w string) error {
		if room -= len(w); room < 0 {
			return errTooLong
		}
		return words(w)
	}
	ask := c.openai
	if call.Kind == tutor.Anthropic {
		ask = c.anthropic
	}
	used, known, err := ask(limited, call, say)
	if err != nil && limited.Err() != nil && ctx.Err() == nil {
		err = errors.Join(context.Cause(limited), err)
	}
	return used, known, hide(err, call.Key)
}

// hide takes the key out of an error; some servers repeat it in theirs.
func hide(err error, key string) error {
	if err == nil || key == "" || !strings.Contains(err.Error(), key) {
		return err
	}
	return errors.New(strings.ReplaceAll(err.Error(), key, "[key]"))
}

// Package webhook delivers notices by HTTP POST.
package webhook

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"net/url"
	"time"

	"katalab/internal/notice"
)

// Timeout bounds one delivery; it must stay well below notice.StallAfter.
const Timeout = 10 * time.Second

// Sender implements notice.Sender.
type Sender struct{ client *http.Client }

var _ notice.Sender = Sender{}

// New returns a sender. It follows no redirects, so a permitted host cannot
// pass a notice on to another one.
func New() Sender {
	return Sender{client: &http.Client{
		Timeout:       Timeout,
		CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse },
	}}
}

type payload struct {
	ID    string `json:"id"`
	Title string `json:"title"`
	Text  string `json:"text"`
}

// Send posts the message as JSON; every 2xx answer counts as delivered.
func (s Sender) Send(ctx context.Context, m notice.Message) error {
	body, err := json.Marshal(payload{ID: m.ID.String(), Title: m.Title, Text: m.Text})
	if err != nil {
		return err
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, m.URL, bytes.NewReader(body))
	if err != nil {
		return errors.New("the webhook address is not usable")
	}
	req.Header.Set("Content-Type", "application/json")
	// The same for every attempt, so the receiver can drop a repetition.
	req.Header.Set("Idempotency-Key", m.ID.String())
	res, err := s.client.Do(req)
	if err != nil {
		slog.Warn("webhook", "notice", m.ID, "err", err)
		if ue := (*url.Error)(nil); errors.As(err, &ue) && ue.Timeout() {
			return errors.New("the webhook did not answer in time")
		}
		return errors.New("the webhook could not be reached")
	}
	defer res.Body.Close()
	_, _ = io.CopyN(io.Discard, res.Body, 64<<10)
	if res.StatusCode < 200 || res.StatusCode > 299 {
		return fmt.Errorf("the webhook answered %d", res.StatusCode)
	}
	return nil
}

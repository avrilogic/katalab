// Package notice is the example module: a notice is written, approved and
// then posted to a webhook, never twice at a time and never again once
// delivered. This package is its core: the rules (notice.go), the use cases
// (service.go) and the ports (ports.go). SQL, HTTP and protobuf live in the
// packages below it.
package notice

import (
	"net/url"
	"slices"
	"strings"
	"time"
	"unicode/utf8"
	"uuid"

	"katalab/internal/kernel"
)

// State of a notice: draft → approved → sending → delivered or failed. A
// failed notice can be sent again.
type State string

const (
	Draft     State = "draft"
	Approved  State = "approved"
	Sending   State = "sending"
	Delivered State = "delivered"
	Failed    State = "failed"
)

const (
	maxTitle = 120
	maxText  = 4000
	maxURL   = 500
	maxError = 300

	// StallAfter is how long a delivery can take at most. A notice that is
	// `sending` for longer was cut off by a stop of the service.
	StallAfter = 2 * time.Minute
)

// Data is a notice as it is stored and shown: plain values without rules.
// Changing it changes nothing but the copy.
type Data struct {
	ID         uuid.UUID
	OwnerID    uuid.UUID
	Version    int64
	State      State
	Title      string
	Text       string
	WebhookURL string
	Attempts   int
	LastError  string
	CreatedAt  time.Time
	UpdatedAt  time.Time
	// SendingSince and DeliveredAt are zero until they happen.
	SendingSince time.Time
	DeliveredAt  time.Time
}

// Notice is the aggregate. Its fields are closed, so a state changes only
// through the methods below.
type Notice struct{ d Data }

// Restore rebuilds a stored notice; only stores call it.
func Restore(d Data) *Notice { return &Notice{d: d} }

// Data returns a copy of the values.
func (n *Notice) Data() Data { return n.d }

// Content is what a person writes.
type Content struct {
	Title      string
	Text       string
	WebhookURL string
}

// Hosts are the host names webhooks may go to. The list keeps the service
// from calling any address somebody types in.
type Hosts []string

func (h Hosts) check(address string) error {
	u, err := url.Parse(address)
	if err != nil || (u.Scheme != "http" && u.Scheme != "https") || u.Hostname() == "" || u.User != nil {
		return kernel.Fail(kernel.Invalid, "webhook address must be an http or https URL without a user name")
	}
	if !slices.Contains(h, strings.ToLower(u.Hostname())) {
		return kernel.Fail(kernel.Invalid, "webhook host %q is not allowed; add it to KATALAB_WEBHOOK_HOSTS", u.Hostname())
	}
	return nil
}

func (c Content) clean(hosts Hosts) (Content, error) {
	c.Title = strings.TrimSpace(c.Title)
	c.Text = strings.TrimSpace(c.Text)
	c.WebhookURL = strings.TrimSpace(c.WebhookURL)
	if n := utf8.RuneCountInString(c.Title); n < 1 || n > maxTitle {
		return c, kernel.Fail(kernel.Invalid, "title must have 1 to %d characters", maxTitle)
	}
	if utf8.RuneCountInString(c.Text) > maxText {
		return c, kernel.Fail(kernel.Invalid, "text must have at most %d characters", maxText)
	}
	if len(c.WebhookURL) > maxURL {
		return c, kernel.Fail(kernel.Invalid, "webhook address must have at most %d characters", maxURL)
	}
	return c, hosts.check(c.WebhookURL)
}

// New writes a draft.
func New(id, owner uuid.UUID, c Content, hosts Hosts, now time.Time) (*Notice, error) {
	c, err := c.clean(hosts)
	if err != nil {
		return nil, err
	}
	return &Notice{Data{
		ID: id, OwnerID: owner, Version: 1, State: Draft,
		Title: c.Title, Text: c.Text, WebhookURL: c.WebhookURL,
		CreatedAt: now, UpdatedAt: now,
	}}, nil
}

// Edit replaces the content of a draft.
func (n *Notice) Edit(c Content, hosts Hosts, now time.Time) error {
	if n.d.State != Draft {
		return kernel.Fail(kernel.Precondition, "only a draft can be edited; this notice is %s", n.d.State)
	}
	c, err := c.clean(hosts)
	if err != nil {
		return err
	}
	n.d.Title, n.d.Text, n.d.WebhookURL, n.d.UpdatedAt = c.Title, c.Text, c.WebhookURL, now
	return nil
}

// Approve freezes a draft.
func (n *Notice) Approve(now time.Time) error {
	if n.d.State != Draft {
		return kernel.Fail(kernel.Precondition, "only a draft can be approved; this notice is %s", n.d.State)
	}
	n.d.State, n.d.UpdatedAt = Approved, now
	return nil
}

// StartSending claims the notice for one delivery. The claim is saved before
// the network is touched; a second caller finds `sending` and stops.
func (n *Notice) StartSending(hosts Hosts, now time.Time) error {
	if n.d.State != Approved && n.d.State != Failed && !n.Stalled(now) {
		return kernel.Fail(kernel.Precondition, "only an approved or failed notice can be sent; this notice is %s", n.d.State)
	}
	// The list may have changed since the notice was written.
	if err := hosts.check(n.d.WebhookURL); err != nil {
		return err
	}
	n.d.State, n.d.SendingSince, n.d.UpdatedAt = Sending, now, now
	n.d.LastError = ""
	n.d.Attempts++
	return nil
}

// MarkDelivered ends a delivery that arrived.
func (n *Notice) MarkDelivered(now time.Time) error {
	if n.d.State != Sending {
		return kernel.Fail(kernel.Precondition, "the notice is not being sent; it is %s", n.d.State)
	}
	n.d.State, n.d.DeliveredAt, n.d.UpdatedAt = Delivered, now, now
	return nil
}

// MarkFailed ends a delivery that did not arrive.
func (n *Notice) MarkFailed(reason string, now time.Time) error {
	if n.d.State != Sending {
		return kernel.Fail(kernel.Precondition, "the notice is not being sent; it is %s", n.d.State)
	}
	if r := []rune(reason); len(r) > maxError {
		reason = string(r[:maxError])
	}
	n.d.State, n.d.LastError, n.d.UpdatedAt = Failed, reason, now
	return nil
}

// CheckDelete refuses to delete a notice while it is on its way.
func (n *Notice) CheckDelete(now time.Time) error {
	if n.d.State == Sending && !n.Stalled(now) {
		return kernel.Fail(kernel.Precondition, "the notice is being sent; wait for the result")
	}
	return nil
}

// Stalled reports a delivery the service never finished. Whether it arrived
// is unknown, so a person decides about sending it again.
func (n *Notice) Stalled(now time.Time) bool {
	return n.d.State == Sending && now.Sub(n.d.SendingSince) > StallAfter
}
